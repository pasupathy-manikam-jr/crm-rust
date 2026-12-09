//! PHP `WorkflowRuleController` + `WorkflowRuleRequest` (`can:manage-users`): "when a <module> is <event> and every
//! condition holds, run the actions" (`crm::workflows` runs them).

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidationRule};
use serde_json::{Map, Value, json};

use crate::crm;
use crate::crm::workflows::{self, EVENTS, Module, OPERATORS, UNARY};
use crate::i18n::{t, tr};
use crate::models::WorkflowRule;

/// The keys each action keeps once validated (PHP's `validated()`): only those with rules.
const ACTION_KEYS: [(&str, &[&str]); 4] = [
    ("set_field", &["type", "field", "value"]),
    ("create_task", &["type", "subject", "due_in_days"]),
    ("send_email", &["type", "to", "subject", "body"]),
    ("require_approval", &["type"]),
];

pub async fn index() -> laravel::Result<Page> {
    let rules = WorkflowRule::query()
        .order_by(WorkflowRule::module)
        .order_by(WorkflowRule::id)
        .get()
        .await?;
    let modules: Map<String, Value> = workflows::definitions()
        .await?
        .iter()
        .map(|module| (module.key.to_owned(), module.to_json()))
        .collect();
    let labelled = |pairs: &[(&str, &str)]| -> Map<String, Value> {
        pairs
            .iter()
            .map(|(key, label)| ((*key).to_owned(), json!(t(label))))
            .collect()
    };

    Ok(inertia::render(
        "workflows/index",
        props! {
            rules => rules,
            modules => modules,
            events => labelled(&EVENTS),
            operators => labelled(&OPERATORS),
            unary => UNARY,
        },
    ))
}

pub async fn store(request: Request) -> laravel::Result<Redirect> {
    let input = validated(&request).await?;
    let rule = create!(WorkflowRule {
        name: input.name,
        module: input.module,
        event: input.event,
        conditions: input.conditions,
        actions: input.actions,
        active: input.active,
    })
    .await?;
    crm::toast("success", tr("Rule “:name” added.", &[("name", &rule.name)]))?;

    Ok(Redirect::back())
}

pub async fn update(mut workflow: WorkflowRule, request: Request) -> laravel::Result<Redirect> {
    let input = validated(&request).await?;
    let rule = &mut workflow;
    update!(rule {
        name: input.name,
        module: input.module,
        event: input.event,
        conditions: input.conditions,
        actions: input.actions,
        active: input.active,
    })
    .await?;
    crm::toast("success", tr("Rule “:name” saved.", &[("name", &rule.name)]))?;

    Ok(Redirect::back())
}

pub async fn destroy(workflow: WorkflowRule) -> laravel::Result<Redirect> {
    let name = workflow.name.clone();
    workflow.delete().await?;
    crm::toast("success", tr("Rule “:name” deleted.", &[("name", &name)]))?;

    Ok(Redirect::back())
}

struct RuleInput {
    name: String,
    module: String,
    event: String,
    active: bool,
    conditions: Value,
    actions: Value,
}

/// The rule as submitted, checked against the chosen module's fields and actions. Rules depend on the module and on
/// each action's type, so they're built from the input (as PHP's form request did).
async fn validated(request: &Request) -> laravel::Result<RuleInput> {
    let mut input: Map<String, Value> = request.parse()?;
    let active = is_true(input.get("active"));
    let conditions = list(input.get("conditions"));
    let actions = list(input.get("actions"));
    input.insert("active".to_owned(), json!(active));
    input.insert("conditions".to_owned(), Value::Array(conditions.clone()));
    input.insert("actions".to_owned(), Value::Array(actions.clone()));

    let definitions = workflows::definitions().await?;
    let module = definitions
        .iter()
        .find(|module| input.get("module").and_then(Value::as_str) == Some(module.key));
    rules(&definitions, module, &conditions, &actions)
        .validate(&input)
        .await?;

    let text = |key: &str| input.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
    Ok(RuleInput {
        name: text("name"),
        module: text("module"),
        event: text("event"),
        active,
        conditions: Value::Array(
            conditions
                .iter()
                .map(|condition| only(condition, &["field", "operator", "value"]))
                .collect(),
        ),
        actions: Value::Array(
            actions
                .iter()
                .map(|action| {
                    let kind = action["type"].as_str().unwrap_or_default();
                    let keys = ACTION_KEYS
                        .iter()
                        .find(|(name, _)| *name == kind)
                        .map_or(&["type"][..], |(_, keys)| keys);
                    only(action, keys)
                })
                .collect(),
        ),
    })
}

fn rules(definitions: &[Module], module: Option<&Module>, conditions: &[Value], actions: &[Value]) -> Rules {
    let fields: Vec<&str> =
        module.map_or_else(Vec::new, |module| module.fields.iter().map(|field| field.key).collect());
    let mut rules = Rules::new()
        .field("name", [Rule::required(), Rule::string(), Rule::max_length(255)])
        .field(
            "module",
            [
                Rule::required(),
                Rule::one_of(definitions.iter().map(|module| module.key)),
            ],
        )
        .field("event", [Rule::required(), Rule::one_of(EVENTS.map(|(key, _)| key))])
        .field("conditions", [Rule::max_items(10)])
        .field("actions", [Rule::required(), Rule::min_items(1), Rule::max_items(10)]);

    for (index, condition) in conditions.iter().enumerate() {
        let path = |key: &str| format!("conditions.{index}.{key}");
        let unary = condition["operator"]
            .as_str()
            .is_some_and(|operator| UNARY.contains(&operator));
        let mut value = vec![Rule::string(), Rule::max_length(255)];
        if !unary {
            value.insert(0, Rule::required());
        }
        rules = rules
            .field(path("field"), [Rule::required(), Rule::one_of(fields.clone())])
            .label(path("field"), t("field"))
            .field(
                path("operator"),
                [Rule::required(), Rule::one_of(OPERATORS.map(|(key, _)| key))],
            )
            .label(path("operator"), t("test"))
            .field(path("value"), value)
            .label(path("value"), t("value"));
    }

    for (index, action) in actions.iter().enumerate() {
        let path = |key: &str| format!("actions.{index}.{key}");
        rules = rules
            .field(
                path("type"),
                [
                    Rule::required(),
                    Rule::one_of(module.map_or(&[][..], |module| module.actions).iter().copied()),
                ],
            )
            .label(path("type"), t("action"));
        rules = match action["type"].as_str() {
            Some("set_field") => {
                let settable: Vec<&str> = module.map_or_else(Vec::new, |module| {
                    module
                        .fields
                        .iter()
                        .filter(|field| field.settable)
                        .map(|field| field.key)
                        .collect()
                });
                let field = module.and_then(|module| module.field(action["field"].as_str().unwrap_or_default()));
                rules
                    .field(path("field"), [Rule::required(), Rule::one_of(settable)])
                    .label(path("field"), t("field"))
                    .field(path("value"), value_rules(field))
                    .label(path("value"), t("value"))
            }
            Some("create_task") => rules
                .field(
                    path("subject"),
                    [Rule::required(), Rule::string(), Rule::max_length(255)],
                )
                .label(path("subject"), t("subject"))
                .field(path("due_in_days"), [Rule::custom(Number::whole(0, 365))])
                .label(path("due_in_days"), t("due in")),
            Some("send_email") => rules
                .field(
                    path("to"),
                    [
                        Rule::required(),
                        Rule::string(),
                        Rule::max_length(255),
                        Rule::custom(Recipient),
                    ],
                )
                .label(path("to"), t("recipient"))
                .field(
                    path("subject"),
                    [Rule::required(), Rule::string(), Rule::max_length(255)],
                )
                .label(path("subject"), t("subject"))
                .field(path("body"), [Rule::required(), Rule::string(), Rule::max_length(5000)])
                .label(path("body"), t("message")),
            _ => rules,
        };
    }
    rules
}

/// What Set field may write into a field of its type.
fn value_rules(field: Option<&workflows::Field>) -> Vec<Rule> {
    match field.map(|field| field.kind) {
        Some("select") => {
            let options = field
                .and_then(|field| field.options.as_ref())
                .into_iter()
                .flatten()
                .filter_map(|option| option["value"].as_str().map(str::to_owned));
            vec![Rule::required(), Rule::one_of(options)]
        }
        Some("number") => vec![Rule::required(), Rule::custom(Number::any())],
        Some("date") => vec![Rule::required(), Rule::custom(IsoDate)],
        _ => vec![Rule::string(), Rule::max_length(255)],
    }
}

/// PHP `$request->boolean()`.
fn is_true(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(flag)) => *flag,
        Some(Value::Number(number)) => number.as_i64() == Some(1),
        Some(Value::String(text)) => matches!(text.to_lowercase().as_str(), "1" | "true" | "on" | "yes"),
        _ => false,
    }
}

/// A submitted list, which a form may send as an object keyed by position.
fn list(value: Option<&Value>) -> Vec<Value> {
    match value {
        Some(Value::Array(items)) => items.clone(),
        Some(Value::Object(items)) => items.values().cloned().collect(),
        _ => Vec::new(),
    }
}

fn only(item: &Value, keys: &[&str]) -> Value {
    let kept: Map<String, Value> = keys
        .iter()
        .filter_map(|key| item.get(*key).map(|value| ((*key).to_owned(), value.clone())))
        .collect();
    Value::Object(kept)
}

/// A number, or (`whole`) an integer within a range; blank passes (the field is optional unless `required`).
struct Number {
    whole: bool,
    range: Option<(i64, i64)>,
}

impl Number {
    fn any() -> Self {
        Self {
            whole: false,
            range: None,
        }
    }

    fn whole(min: i64, max: i64) -> Self {
        Self {
            whole: true,
            range: Some((min, max)),
        }
    }
}

impl ValidationRule for Number {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let text = match field.value {
            None => return Ok(()),
            Some(value) => match value.as_str() {
                Some(text) => text.trim().to_owned(),
                None => match value.as_number() {
                    Some(number) => number.to_string(),
                    None => String::new(),
                },
            },
        };
        if text.is_empty() {
            return Ok(());
        }
        if self.whole {
            let Ok(number) = text.parse::<i64>() else {
                return Err(field.reject("The :attribute field must be an integer."));
            };
            if let Some((min, max)) = self.range
                && !(min..=max).contains(&number)
            {
                return Err(field.reject(format!("The :attribute field must be between {min} and {max}.")));
            }
            return Ok(());
        }
        match text.parse::<f64>() {
            Ok(number) if number.is_finite() => Ok(()),
            _ => Err(field.reject("The :attribute field must be a number.")),
        }
    }
}

/// A `Y-m-d` date.
struct IsoDate;

impl ValidationRule for IsoDate {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let valid = field
            .value
            .and_then(|value| value.as_str())
            .is_some_and(|text| text.len() == 10 && text.parse::<laravel::time::civil::Date>().is_ok());
        if valid {
            Ok(())
        } else {
            Err(field.reject("The :attribute field must match the format Y-m-d."))
        }
    }
}

/// Send to the owner, the record's contact, or an email address.
struct Recipient;

impl ValidationRule for Recipient {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(to) = field.value.and_then(|value| value.as_str()) else {
            return Ok(());
        };
        let is_email = to.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
        }) && !to.chars().any(char::is_whitespace);
        if matches!(to, "owner" | "record") || is_email {
            Ok(())
        } else {
            Err(RuleError::invalid(t(
                "Send to the owner, the record’s contact, or a valid email address.",
            )))
        }
    }
}
