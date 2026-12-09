//! PHP `App\Support\Workflows`: what rules can watch, test and do, and the engine that runs them after a record is
//! saved. Saves are noted as they happen (`queue`) and the rules run once the save's transaction commits (`flush`),
//! so a quote is judged on its final totals; several saves of one record in a transaction count as one, as
//! "created" if any was the create, and actions never re-trigger rules.
//!
//! ponytail: runs in the request after commit, not on the queue; move `run` into a queued job if rules start sending
//! many emails.

use std::collections::HashMap;

use laravel::context;
use laravel::mail::{self, Message};
use laravel::model::{Model, create, update};
use laravel::notification;
use laravel::numeric::Decimal;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::RecordType;
use super::options::{LEAD_SOURCES, LEAD_STATUSES, choices};
use crate::clock;
use crate::http::handlers::quotes;
use crate::i18n::{t, tr};
use crate::models::{Account, Activity, Contact, Contract, Deal, Lead, Quote, Stage, SupportCase, User, WorkflowRule};
use crate::notifications::QuoteApproval;

pub const EVENTS: [(&str, &str); 3] = [
    ("created", "is created"),
    ("updated", "is updated"),
    ("saved", "is created or updated"),
];

pub const OPERATORS: [(&str, &str); 8] = [
    ("equals", "is"),
    ("not_equals", "is not"),
    ("greater_than", "is more than"),
    ("less_than", "is less than"),
    ("contains", "contains"),
    ("is_empty", "is empty"),
    ("is_not_empty", "is not empty"),
    ("changed", "changed"),
];

/// Operators that take no value.
pub const UNARY: [&str; 3] = ["is_empty", "is_not_empty", "changed"];

const RECORD_ACTIONS: &[&str] = &["set_field", "create_task", "send_email"];

/// A record type rules can watch: the CRM records and quotes.
pub trait Watched: Model + Serialize {
    const MODULE: &'static str;

    fn key(&self) -> u64;
}

macro_rules! watched {
    ($($model:ty => $module:literal),+ $(,)?) => {$(
        impl Watched for $model {
            const MODULE: &'static str = $module;

            fn key(&self) -> u64 {
                self.id
            }
        }
    )+};
}

watched!(
    Account => "account",
    Contact => "contact",
    Lead => "lead",
    Deal => "deal",
    SupportCase => "case",
    Contract => "contract",
    Quote => "quote",
);

/// A module's fields (for conditions and Set field) and the actions it allows, as the rule editor and validation
/// need them.
pub struct Module {
    pub key: &'static str,
    pub label: String,
    pub fields: Vec<Field>,
    pub actions: &'static [&'static str],
}

#[derive(Serialize)]
pub struct Field {
    pub key: &'static str,
    pub label: String,
    #[serde(rename = "type")]
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<Value>>,
    pub settable: bool,
}

impl Module {
    pub fn field(&self, key: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.key == key)
    }

    pub fn to_json(&self) -> Value {
        json!({ "label": self.label, "fields": self.fields, "actions": self.actions })
    }
}

fn text(key: &'static str, label: &str) -> Field {
    Field {
        key,
        label: t(label),
        kind: "text",
        options: None,
        settable: true,
    }
}

fn number(key: &'static str, label: &str, settable: bool) -> Field {
    Field {
        key,
        label: t(label),
        kind: "number",
        options: None,
        settable,
    }
}

fn date(key: &'static str, label: &str) -> Field {
    Field {
        key,
        label: t(label),
        kind: "date",
        options: None,
        settable: true,
    }
}

fn select(key: &'static str, label: &str, options: Vec<Value>, settable: bool) -> Field {
    Field {
        key,
        label: t(label),
        kind: "select",
        options: Some(options),
        settable,
    }
}

/// Every module, in the rule editor's order.
pub async fn definitions() -> laravel::Result<Vec<Module>> {
    let owners: Vec<Value> = User::query()
        .order_by(User::name)
        .get()
        .await?
        .into_iter()
        .map(|user| json!({ "value": user.id.to_string(), "label": user.name }))
        .collect();
    let stages: Vec<Value> = Stage::query()
        .order_by(Stage::position)
        .get()
        .await?
        .into_iter()
        .map(|stage| json!({ "value": stage.id.to_string(), "label": stage.name }))
        .collect();
    let owner = || select("owner_id", "Owner", owners.clone(), true);
    let lead_statuses: Vec<&str> = LEAD_STATUSES
        .into_iter()
        .filter(|status| *status != "converted")
        .collect();

    Ok(vec![
        Module {
            key: "lead",
            label: t("Lead"),
            actions: RECORD_ACTIONS,
            fields: vec![
                text("first_name", "First name"),
                text("last_name", "Last name"),
                text("company", "Company"),
                text("job_title", "Job title"),
                text("email", "Email"),
                text("phone", "Phone"),
                select("source", "Source", choices(&LEAD_SOURCES), true),
                select("status", "Status", choices(&lead_statuses), true),
                owner(),
            ],
        },
        Module {
            key: "contact",
            label: t("Contact"),
            actions: RECORD_ACTIONS,
            fields: vec![
                text("first_name", "First name"),
                text("last_name", "Last name"),
                text("job_title", "Job title"),
                text("email", "Email"),
                text("phone", "Phone"),
                owner(),
            ],
        },
        Module {
            key: "account",
            label: t("Account"),
            actions: RECORD_ACTIONS,
            fields: vec![
                text("name", "Name"),
                text("industry", "Industry"),
                text("email", "Email"),
                text("phone", "Phone"),
                text("website", "Website"),
                owner(),
            ],
        },
        Module {
            key: "deal",
            label: t("Deal"),
            actions: RECORD_ACTIONS,
            fields: vec![
                text("name", "Name"),
                number("amount", "Amount", true),
                number("probability", "Probability %", true),
                select("stage_id", "Stage", stages, true),
                date("expected_close_date", "Expected close"),
                owner(),
            ],
        },
        Module {
            key: "case",
            label: t("Case"),
            actions: RECORD_ACTIONS,
            fields: vec![
                text("subject", "Subject"),
                select("priority", "Priority", choices(&SupportCase::PRIORITIES), true),
                select("status", "Status", choices(&SupportCase::STATUSES), true),
                owner(),
            ],
        },
        Module {
            key: "contract",
            label: t("Contract"),
            actions: RECORD_ACTIONS,
            fields: vec![
                text("name", "Name"),
                select("status", "Status", choices(&Contract::STATUSES), true),
                number("value", "Value", true),
                date("start_date", "Start date"),
                date("end_date", "End date"),
                owner(),
            ],
        },
        // Quote totals come from its lines and its status from its own buttons, so rules only read them.
        Module {
            key: "quote",
            label: t("Quote"),
            actions: &["set_field", "send_email", "require_approval"],
            fields: vec![
                number("total", "Total", false),
                number("subtotal", "Subtotal", false),
                number("discount_total", "Discount amount", false),
                number("discount_percent", "Discount %", false),
                select("status", "Status", quotes::statuses(), false),
                owner(),
            ],
        },
    ])
}

const PENDING: &str = "workflows.pending";
const RUNNING: &str = "workflows.running";

#[derive(Serialize, Deserialize)]
struct Pending {
    event: String,
    changed: Vec<String>,
}

/// Notes a save (from the model events, as it happens) so its rules run once it commits.
pub fn queue(module: &str, id: u64, event: &str, changed: impl IntoIterator<Item = String>) {
    if is_running() {
        return;
    }
    let mut pending: HashMap<String, Pending> = context::get_hidden(PENDING).unwrap_or_default();
    let entry = pending.entry(format!("{module}:{id}")).or_insert_with(|| Pending {
        event: event.to_owned(),
        changed: Vec::new(),
    });
    for column in changed {
        if !entry.changed.contains(&column) {
            entry.changed.push(column);
        }
    }
    context::add_hidden(PENDING, pending);
}

/// Runs the rules for a noted save (after its transaction committed). A failure is reported, never failing the save.
pub async fn flush(module: &str, id: u64) {
    let mut pending: HashMap<String, Pending> = context::get_hidden(PENDING).unwrap_or_default();
    let Some(entry) = pending.remove(&format!("{module}:{id}")) else {
        return;
    };
    context::add_hidden(PENDING, pending);
    if let Err(error) = run(module, id, &entry.event, &entry.changed).await {
        laravel::report(error);
    }
}

fn is_running() -> bool {
    context::get_hidden::<bool>(RUNNING).unwrap_or(false)
}

/// Runs the module's active rules for the event on the record as it is now. `changed` lists the columns an update
/// changed, for the "changed" operator.
pub async fn run(module: &str, id: u64, event: &str, changed: &[String]) -> laravel::Result<()> {
    let rules = WorkflowRule::query()
        .filter(
            WorkflowRule::module.eq(module)
                & WorkflowRule::active.eq(true)
                & WorkflowRule::event.is_in([event, "saved"]),
        )
        .order_by(WorkflowRule::id)
        .get()
        .await?;
    if rules.is_empty() {
        return Ok(());
    }
    let Some(mut subject) = Subject::load(module, id).await? else {
        return Ok(());
    };

    context::add_hidden(RUNNING, true);
    let result = apply(rules, &mut subject, event, changed).await;
    context::forget_hidden(RUNNING);
    result
}

async fn apply(
    rules: Vec<WorkflowRule>,
    subject: &mut Subject,
    event: &str,
    changed: &[String],
) -> laravel::Result<()> {
    for mut rule in rules {
        let conditions = rule.conditions.as_array().cloned().unwrap_or_default();
        if !matches(&conditions, &subject.to_json()?, event, changed) {
            continue;
        }
        for action in rule.actions.as_array().cloned().unwrap_or_default() {
            // One failing action (say, a bounced email) mustn't undo the user's save or the other actions...
            if let Err(error) = perform(&action, subject).await {
                laravel::report(error);
            }
        }
        update!(rule { runs_count += 1 }).await?;
    }
    Ok(())
}

/// Whether the record (as JSON) passes every condition.
pub fn matches(conditions: &[Value], record: &Value, event: &str, changed: &[String]) -> bool {
    conditions.iter().all(|condition| {
        let field = condition["field"].as_str().unwrap_or_default();
        let value = value_of(record, field);
        let expected = text_of(&condition["value"]).unwrap_or_default();
        let expected = expected.trim();

        match condition["operator"].as_str().unwrap_or_default() {
            "equals" => value.unwrap_or_default().eq_ignore_ascii_case(expected),
            "not_equals" => !value.unwrap_or_default().eq_ignore_ascii_case(expected),
            "greater_than" => value.is_some_and(|value| compare(&value, expected).is_gt()),
            "less_than" => value.is_some_and(|value| compare(&value, expected).is_lt()),
            "contains" => {
                !expected.is_empty()
                    && value
                        .unwrap_or_default()
                        .to_lowercase()
                        .contains(&expected.to_lowercase())
            }
            "is_empty" => value.is_none_or(|value| value.is_empty()),
            "is_not_empty" => value.is_some_and(|value| !value.is_empty()),
            "changed" => event == "created" || changed.iter().any(|column| column == field),
            _ => false,
        }
    })
}

/// Numbers compare as numbers; anything else (dates are Y-m-d) as text.
fn compare(value: &str, expected: &str) -> std::cmp::Ordering {
    match (value.trim().parse::<f64>(), expected.parse::<f64>()) {
        (Ok(value), Ok(expected)) => value.total_cmp(&expected),
        _ => value.cmp(expected),
    }
}

/// A field's value as text: booleans as 1/0, null as none.
fn value_of(record: &Value, field: &str) -> Option<String> {
    text_of(record.get(field)?)
}

fn text_of(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(if *flag { "1" } else { "0" }.to_owned()),
        _ => None,
    }
}

async fn perform(action: &Value, subject: &mut Subject) -> laravel::Result<()> {
    let text = |key: &str| action[key].as_str().unwrap_or_default().to_owned();
    match action["type"].as_str().unwrap_or_default() {
        "set_field" => {
            let value = text_of(&action["value"]).filter(|value| !value.is_empty());
            subject.set_field(&text("field"), value.as_deref()).await
        }
        "create_task" => create_task(subject, &text("subject"), &action["due_in_days"]).await,
        "send_email" => send_email(subject, &text("to"), &text("subject"), &text("body")).await,
        "require_approval" => match subject {
            Subject::Quote(quote) => require_approval(quote).await,
            _ => Ok(()),
        },
        _ => Ok(()),
    }
}

async fn create_task(subject: &Subject, title: &str, due_in_days: &Value) -> laravel::Result<()> {
    let due_at = match text_of(due_in_days).filter(|days| !days.is_empty()) {
        Some(days) => {
            let days: i64 = days.trim().parse().unwrap_or_default();
            Some(clock::at(clock::today().checked_add(days.days())?.at(9, 0, 0, 0)))
        }
        None => None,
    };
    create!(Activity {
        kind: "task",
        subject: fill(title, subject).await?,
        due_at,
        owner_id: subject.owner_id(),
        regarding_type: subject.module(),
        regarding_id: subject.id(),
    })
    .await?;
    Ok(())
}

async fn send_email(subject: &Subject, to: &str, title: &str, body: &str) -> laravel::Result<()> {
    let address = match to {
        "owner" => User::find(subject.owner_id()).await?.map(|owner| owner.email),
        "record" => subject.email().await?,
        address => Some(address.to_owned()),
    };
    let Some(address) = address.filter(|address| !address.is_empty()) else {
        return Ok(());
    };
    let message = Message::new()
        .subject(fill(title, subject).await?)
        .text(fill(body, subject).await?);
    mail::to(address.as_str()).send(message).await?;
    Ok(())
}

/// Lock a draft quote until a manager decides. A quote that already has a decision is left alone until it is
/// edited (editing clears the decision).
async fn require_approval(quote: &mut Quote) -> laravel::Result<()> {
    if quote.status != "draft" || quote.approval_decision.is_some() {
        return Ok(());
    }
    update!(quote {
        status: "pending_approval"
    })
    .await?;

    let owner = User::find(quote.owner_id)
        .await?
        .map(|owner| owner.name)
        .unwrap_or_default();
    let total = quote.total.to_string();
    let discount = discount_percent(quote);
    let subject = tr("Approval needed: :number", &[("number", &quote.number)]);
    let line = tr(
        ":owner's quote :number (total :total, discount :discount%) needs your approval before it can be sent.",
        &[
            ("owner", &owner),
            ("number", &quote.number),
            ("total", &total),
            ("discount", &discount),
        ],
    );
    for approver in quote.approvers().await? {
        notification::to(&approver)
            .send(QuoteApproval {
                quote_id: quote.id,
                subject: subject.clone(),
                line: line.clone(),
            })
            .await?;
    }
    Ok(())
}

/// PHP `Quote::discount_percent`: the discount as a share of the subtotal, to 2 places ("20", "15.5").
fn discount_percent(quote: &Quote) -> String {
    let subtotal = quote.subtotal.to_f64().unwrap_or_default();
    let discount = quote.discount_total.to_f64().unwrap_or_default();
    let percent = if subtotal > 0.0 {
        (discount / subtotal * 10_000.0).round() / 100.0
    } else {
        0.0
    };
    percent.to_string()
}

/// Replace `{field}` placeholders with the record's values; `{url}` links to the record and `{owner}` names its owner.
pub async fn fill(text: &str, subject: &Subject) -> laravel::Result<String> {
    let record = subject.to_json()?;
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        filled.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let name_length = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        if name_length == 0 || !after[name_length..].starts_with('}') {
            filled.push('{');
            rest = after;
            continue;
        }
        let name = &after[..name_length];
        let value = match name {
            "url" => subject.url()?,
            "owner" => User::find(subject.owner_id())
                .await?
                .map(|owner| owner.name)
                .unwrap_or_default(),
            field => value_of(&record, field).unwrap_or_default(),
        };
        filled.push_str(&value);
        rest = &after[name_length + 1..];
    }
    filled.push_str(rest);
    Ok(filled)
}

/// The record a rule runs on.
pub enum Subject {
    Account(Account),
    Contact(Contact),
    Lead(Lead),
    Deal(Deal),
    Case(SupportCase),
    Contract(Contract),
    Quote(Quote),
}

impl Subject {
    pub async fn load(module: &str, id: u64) -> laravel::Result<Option<Self>> {
        Ok(match module {
            "account" => Account::find(id).await?.map(Self::Account),
            "contact" => Contact::find(id).await?.map(Self::Contact),
            "lead" => Lead::find(id).await?.map(Self::Lead),
            "deal" => Deal::find(id).await?.map(Self::Deal),
            "case" => SupportCase::find(id).await?.map(Self::Case),
            "contract" => Contract::find(id).await?.map(Self::Contract),
            "quote" => Quote::find(id).await?.map(Self::Quote),
            _ => None,
        })
    }

    fn kind(&self) -> Option<RecordType> {
        RecordType::parse(self.module())
    }

    fn module(&self) -> &'static str {
        match self {
            Self::Account(_) => Account::MODULE,
            Self::Contact(_) => Contact::MODULE,
            Self::Lead(_) => Lead::MODULE,
            Self::Deal(_) => Deal::MODULE,
            Self::Case(_) => SupportCase::MODULE,
            Self::Contract(_) => Contract::MODULE,
            Self::Quote(_) => Quote::MODULE,
        }
    }

    fn id(&self) -> u64 {
        match self {
            Self::Account(record) => record.id,
            Self::Contact(record) => record.id,
            Self::Lead(record) => record.id,
            Self::Deal(record) => record.id,
            Self::Case(record) => record.id,
            Self::Contract(record) => record.id,
            Self::Quote(record) => record.id,
        }
    }

    fn owner_id(&self) -> u64 {
        match self {
            Self::Account(record) => record.owner_id,
            Self::Contact(record) => record.owner_id,
            Self::Lead(record) => record.owner_id,
            Self::Deal(record) => record.owner_id,
            Self::Case(record) => record.owner_id,
            Self::Contract(record) => record.owner_id,
            Self::Quote(record) => record.owner_id,
        }
    }

    /// The record's columns as conditions and placeholders read them (a quote also has its `discount_percent`).
    pub fn to_json(&self) -> laravel::Result<Value> {
        Ok(match self {
            Self::Account(record) => json!(record),
            Self::Contact(record) => json!(record),
            Self::Lead(record) => json!(record),
            Self::Deal(record) => json!(record),
            Self::Case(record) => json!(record),
            Self::Contract(record) => json!(record),
            Self::Quote(quote) => {
                let mut record = json!(quote);
                record["discount_percent"] = json!(discount_percent(quote));
                record
            }
        })
    }

    fn url(&self) -> laravel::Result<String> {
        match (self, self.kind()) {
            (Self::Quote(quote), _) => laravel::prelude::route!(quotes::show, quote.id),
            (_, Some(kind)) => kind.url(self.id()),
            (_, None) => Ok(String::new()),
        }
    }

    /// The record's own email, or its contact's.
    async fn email(&self) -> laravel::Result<Option<String>> {
        let contact_id = match self {
            Self::Account(record) => return Ok(record.email.clone()),
            Self::Contact(record) => return Ok(record.email.clone()),
            Self::Lead(record) => return Ok(record.email.clone()),
            Self::Deal(record) => record.contact_id,
            Self::Case(record) => record.contact_id,
            Self::Contract(record) => record.contact_id,
            Self::Quote(record) => record.contact_id,
        };
        Ok(match contact_id {
            Some(id) => Contact::find(id).await?.and_then(|contact| contact.email),
            None => None,
        })
    }

    /// Set field: writes one settable column through the model, so its hooks (a deal's stage, a case's SLA) and
    /// events (webhooks) follow.
    async fn set_field(&mut self, field: &str, value: Option<&str>) -> laravel::Result<()> {
        let text = || value.map(str::to_owned);
        match self {
            Self::Lead(lead) => {
                let update = lead.update();
                match field {
                    "first_name" => update.first_name(required(value)?),
                    "last_name" => update.last_name(required(value)?),
                    "company" => update.company(text()),
                    "job_title" => update.job_title(text()),
                    "email" => update.email(text()),
                    "phone" => update.phone(text()),
                    "source" => update.source(text()),
                    "status" => update.status(required(value)?),
                    "owner_id" => update.owner_id(id(value)?),
                    _ => return Err(unknown(field)),
                }
                .await
            }
            Self::Contact(contact) => {
                let update = contact.update();
                match field {
                    "first_name" => update.first_name(required(value)?),
                    "last_name" => update.last_name(required(value)?),
                    "job_title" => update.job_title(text()),
                    "email" => update.email(text()),
                    "phone" => update.phone(text()),
                    "owner_id" => update.owner_id(id(value)?),
                    _ => return Err(unknown(field)),
                }
                .await
            }
            Self::Account(account) => {
                let update = account.update();
                match field {
                    "name" => update.name(required(value)?),
                    "industry" => update.industry(text()),
                    "email" => update.email(text()),
                    "phone" => update.phone(text()),
                    "website" => update.website(text()),
                    "owner_id" => update.owner_id(id(value)?),
                    _ => return Err(unknown(field)),
                }
                .await
            }
            Self::Deal(deal) => {
                let update = deal.update();
                match field {
                    "name" => update.name(required(value)?),
                    "amount" => update.amount(decimal(value)?),
                    "probability" => update.probability(parse::<u8>(value)?),
                    "stage_id" => update.stage_id(id(value)?),
                    "expected_close_date" => update.expected_close_date(Some(parse::<Date>(value)?)),
                    "owner_id" => update.owner_id(id(value)?),
                    _ => return Err(unknown(field)),
                }
                .await
            }
            Self::Case(case) => {
                let update = case.update();
                match field {
                    "subject" => update.subject(required(value)?),
                    "priority" => update.priority(required(value)?),
                    "status" => update.status(required(value)?),
                    "owner_id" => update.owner_id(id(value)?),
                    _ => return Err(unknown(field)),
                }
                .await
            }
            Self::Contract(contract) => {
                let update = contract.update();
                match field {
                    "name" => update.name(required(value)?),
                    "status" => update.status(required(value)?),
                    "value" => update.value(decimal(value)?),
                    "start_date" => update.start_date(parse::<Date>(value)?),
                    "end_date" => update.end_date(parse::<Date>(value)?),
                    "owner_id" => update.owner_id(id(value)?),
                    _ => return Err(unknown(field)),
                }
                .await
            }
            Self::Quote(quote) => {
                let update = quote.update();
                match field {
                    "owner_id" => update.owner_id(id(value)?),
                    _ => return Err(unknown(field)),
                }
                .await
            }
        }
    }
}

fn required(value: Option<&str>) -> laravel::Result<String> {
    value
        .map(str::to_owned)
        .ok_or_else(|| laravel::Error::msg("A workflow rule can't clear a required field."))
}

fn id(value: Option<&str>) -> laravel::Result<u64> {
    parse(value)
}

fn decimal(value: Option<&str>) -> laravel::Result<Decimal> {
    parse(value)
}

fn parse<T: std::str::FromStr>(value: Option<&str>) -> laravel::Result<T> {
    value
        .and_then(|value| value.trim().parse().ok())
        .ok_or_else(|| laravel::Error::msg(format!("A workflow rule set an invalid value: {value:?}.")))
}

fn unknown(field: &str) -> laravel::Error {
    laravel::Error::msg(format!("Workflow rules can't set `{field}`."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditions_compare_numbers_as_numbers_and_text_case_insensitively() {
        let record = json!({ "amount": "60000.00", "source": "Website", "email": null });
        let condition = |field: &str, operator: &str, value: &str| {
            vec![json!({ "field": field, "operator": operator, "value": value })]
        };

        assert!(matches(
            &condition("amount", "greater_than", "50000"),
            &record,
            "updated",
            &[]
        ));
        assert!(!matches(
            &condition("amount", "less_than", "9000"),
            &record,
            "updated",
            &[]
        ));
        assert!(matches(
            &condition("source", "equals", "website"),
            &record,
            "created",
            &[]
        ));
        assert!(matches(
            &condition("source", "contains", "SITE"),
            &record,
            "created",
            &[]
        ));
        assert!(matches(&condition("email", "is_empty", ""), &record, "created", &[]));
        assert!(!matches(
            &condition("amount", "changed", ""),
            &record,
            "updated",
            &["name".into()]
        ));
        assert!(matches(
            &condition("amount", "changed", ""),
            &record,
            "updated",
            &["amount".into()]
        ));
    }
}
