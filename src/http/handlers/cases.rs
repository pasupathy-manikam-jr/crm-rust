//! Support cases (PHP `SupportCaseController`). The route parameter is `{case}`, not the model's `{support_case}`,
//! so handlers load the case by id.

pub mod status;

use laravel::inertia::{self, Page, Props, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::{Value, json};

use crate::crm::list::{ListQuery, Listing, visible};
use crate::crm::options::{self, brief, choices, person};
use crate::crm::rules::{self, Visible};
use crate::crm::{self, RecordType, audit, custom_fields, tabs};
use crate::i18n::tr;
use crate::models::{Account, Contact, SupportCase, User};

const KIND: RecordType = RecordType::Case;

const LISTING: Listing = Listing {
    kind: Some(KIND),
    searchable: &["number", "subject"],
    sortable: &["number", "subject", "priority", "status", "sla_due_at", "created_at"],
    default_sort: "sla_due_at",
    default_direction: "asc",
};

#[laravel::input(fills = SupportCase)]
pub struct CaseForm {
    #[validate(required, max_length(255))]
    pub subject: String,
    #[validate(max_length(10000))]
    pub description: Option<String>,
    pub account_id: Option<u64>,
    pub contact_id: Option<u64>,
    #[validate(required)]
    pub priority: String,
    #[validate(required)]
    pub status: String,
    #[validate(required)]
    pub owner_id: u64,
    #[fill(skip)]
    #[serde(default)]
    pub custom_fields: Option<custom_fields::Submitted>,
}

impl ValidatesRequest for CaseForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        rules::authorize_record(request, KIND).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user = rules::user(request).await?;
        let rules = rules
            .field("priority", [Rule::one_of(SupportCase::PRIORITIES)])
            .field("status", [Rule::one_of(SupportCase::STATUSES)])
            .field(
                "account_id",
                [Rule::custom(Visible::of(
                    RecordType::Account,
                    &user,
                    "Choose one of your accounts.",
                ))],
            )
            .field(
                "contact_id",
                [Rule::custom(Visible::of(
                    RecordType::Contact,
                    &user,
                    "Choose one of your contacts.",
                ))],
            );
        rules::record_form(KIND, request, rules).await
    }
}

/// Soonest SLA due time first. `status=active` (the default) hides resolved and closed cases; `status=breached`
/// shows only open cases past their due time.
pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let query = ListQuery::from_request(&request);
    let status = match query.get("status") {
        "" => "active",
        status => status,
    };
    let priority = Some(query.get("priority")).filter(|priority| SupportCase::PRIORITIES.contains(priority));
    let builder = visible(SupportCase::query(), &user)
        .await?
        .with(SupportCase::owner)
        .with(SupportCase::account)
        .when(status == "active", |builder| {
            builder.filter(SupportCase::resolved_at.is_null())
        })
        .when(status == "breached", |builder| builder.filter(SupportCase::breached()))
        .when(SupportCase::STATUSES.contains(&status), |builder| {
            builder.filter(SupportCase::status.eq(status))
        })
        .when_some(priority, |builder, priority| {
            builder.filter(SupportCase::priority.eq(priority))
        });
    let (cases, mut filters) = LISTING.paginate(&query, builder).await?;
    filters.insert("status".to_owned(), json!(if status == "active" { "" } else { status }));
    filters.insert("priority".to_owned(), json!(priority.unwrap_or_default()));

    let mut page = props! {
        prefill => query.record_defaults(),
        cases => cases.map(|case| row(&case)),
        filters => filters,
    };
    page.extend(form_options(&user).await?);
    Ok(inertia::render("cases/index", page))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    let case = find(&user, id).await?;

    let owner = User::find(case.owner_id).await?;
    let account = match case.account_id {
        Some(id) => Account::find(id).await?.filter(|account| account.deleted_at.is_none()),
        None => None,
    };
    let contact = match case.contact_id {
        Some(id) => Contact::find(id).await?.filter(|contact| contact.deleted_at.is_none()),
        None => None,
    };

    let mut page = props! {
        supportCase => crm::to_json(&case, [
            ("owner", person(owner.as_ref())),
            ("account", account.map_or(Value::Null, |account| brief(account.id, &account.name))),
            ("contact", contact.map_or(Value::Null, |contact| json!({
                "id": contact.id, "first_name": contact.first_name, "last_name": contact.last_name, "email": contact.email,
            }))),
        ]),
    };
    page.extend(form_options(&user).await?);
    page.extend(tabs::props(KIND, case.id).await?);
    Ok(inertia::render("cases/show", page))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CaseForm>,
) -> laravel::Result<Redirect> {
    let custom = custom_fields::merge(KIND, None, input.custom_fields.as_ref()).await?;
    let case = create!(SupportCase {
        custom_fields: custom,
        ..&input
    })
    .await?;
    audit::created(KIND, &case, Some(user.id)).await?;
    crm::toast("success", tr(":number opened.", &[("number", &case.number)]))?;

    Ok(redirect!(show, case.id))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<CaseForm>,
) -> laravel::Result<Redirect> {
    let mut case = find(&user, id).await?;
    let before = json!(case);
    let custom = custom_fields::merge(KIND, case.custom_fields.as_ref(), input.custom_fields.as_ref()).await?;
    update!(case {
        custom_fields: custom,
        ..&input
    })
    .await?;
    audit::updated(KIND, &before, &case, Some(user.id)).await?;
    crm::toast("success", tr(":number updated.", &[("number", &case.number)]))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let mut case = find(&user, id).await?;
    update!(case {
        deleted_at: laravel::now()
    })
    .await?;
    audit::deleted(KIND, case.id, Some(user.id)).await?;
    crm::toast("success", tr(":number deleted.", &[("number", &case.number)]))?;

    Ok(redirect!(index))
}

/// The case, or a 404 when it's deleted or outside the user's visibility.
pub(crate) async fn find(user: &User, id: u64) -> laravel::Result<SupportCase> {
    let case = SupportCase::find_or_fail(id).await?;
    crm::ensure_visible(user, case.owner_id, case.deleted_at).await?;
    Ok(case)
}

async fn form_options(user: &User) -> laravel::Result<Props> {
    Ok(props! {
        owners => options::owners(user).await?,
        accounts => options::accounts(user).await?,
        contacts => options::contacts(user).await?,
        statuses => choices(&SupportCase::STATUSES),
        priorities => choices(&SupportCase::PRIORITIES),
    })
}

fn row(case: &SupportCase) -> Value {
    let account = case
        .account
        .try_loaded()
        .and_then(Option::as_ref)
        .map_or(Value::Null, |account| brief(account.id, &account.name));
    crm::to_json(case, [("owner", person(case.owner.try_loaded())), ("account", account)])
}
