pub mod conversion;

use laravel::inertia::{self, Page, Props, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::{Value, json};

use crate::crm::list::{ListQuery, Listing, visible};
use crate::crm::options::{self, LEAD_SOURCES, LEAD_STATUSES, brief, choices, person};
use crate::crm::{self, RecordType, audit, custom_fields, duplicates, rules, tabs};
use crate::i18n::tr;
use crate::models::{Account, Contact, Deal, Lead, User};

const KIND: RecordType = RecordType::Lead;

const LISTING: Listing = Listing {
    kind: Some(KIND),
    searchable: &["first_name", "last_name", "company", "email", "phone"],
    sortable: &["last_name", "company", "status", "created_at"],
    default_sort: "created_at",
    default_direction: "desc",
};

#[laravel::input(fills = Lead)]
pub struct LeadForm {
    #[validate(required, max_length(255))]
    pub first_name: String,
    #[validate(required, max_length(255))]
    pub last_name: String,
    #[validate(max_length(255))]
    pub company: Option<String>,
    #[validate(max_length(255))]
    pub job_title: Option<String>,
    #[validate(email, max_length(255))]
    pub email: Option<String>,
    #[validate(max_length(50))]
    pub phone: Option<String>,
    pub source: Option<String>,
    #[validate(required)]
    pub status: String,
    #[validate(required)]
    pub owner_id: u64,
    #[fill(skip)]
    #[serde(default)]
    pub custom_fields: Option<custom_fields::Submitted>,
}

impl ValidatesRequest for LeadForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        rules::authorize_record(request, KIND).await
    }

    /// Only conversion sets "converted", and a converted lead keeps it.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let converted = match request.route("lead").and_then(|id| id.parse::<u64>().ok()) {
            Some(id) => Lead::find(id).await?.is_some_and(|lead| lead.is_converted()),
            None => false,
        };
        let statuses: Vec<&str> = if converted {
            vec!["converted"]
        } else {
            LEAD_STATUSES
                .into_iter()
                .filter(|status| *status != "converted")
                .collect()
        };
        let rules = rules
            .field("status", [Rule::one_of(statuses)])
            .field("source", [Rule::one_of(LEAD_SOURCES)]);
        rules::record_form(KIND, request, rules).await
    }
}

pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let query = ListQuery::from_request(&request);
    let status = Some(query.get("status")).filter(|status| LEAD_STATUSES.contains(status));
    let builder = visible(Lead::query(), &user)
        .await?
        .with(Lead::owner)
        .when_some(status, |builder, status| builder.filter(Lead::status.eq(status)));
    let (leads, mut filters) = LISTING.paginate(&query, builder).await?;
    filters.insert("status".to_owned(), json!(status.unwrap_or_default()));

    let mut page = props! {
        leads => leads.map(|lead| crm::to_json(&lead, [("owner", person(lead.owner.try_loaded()))])),
        csvFields => options::csv_fields(KIND).await?,
        filters => filters,
    };
    page.extend(form_options(&user).await?);
    Ok(inertia::render("leads/index", page))
}

pub async fn show(Authenticated(user): Authenticated<User>, lead: Lead) -> laravel::Result<Page> {
    crm::ensure_visible(&user, lead.owner_id, lead.deleted_at).await?;

    let owner = User::find(lead.owner_id).await?;
    let account = match lead.converted_account_id {
        Some(id) => Account::find(id).await?.filter(|account| account.deleted_at.is_none()),
        None => None,
    };
    let contact = match lead.converted_contact_id {
        Some(id) => Contact::find(id).await?.filter(|contact| contact.deleted_at.is_none()),
        None => None,
    };
    let deal = match lead.converted_deal_id {
        Some(id) => Deal::find(id).await?.filter(|deal| deal.deleted_at.is_none()),
        None => None,
    };

    let mut page = props! {
        lead => crm::to_json(&lead, [
            ("owner", person(owner.as_ref())),
            ("converted_account", account.map_or(Value::Null, |account| brief(account.id, &account.name))),
            ("converted_contact", contact.map_or(Value::Null, |contact| {
                json!({ "id": contact.id, "first_name": contact.first_name, "last_name": contact.last_name })
            })),
            ("converted_deal", deal.map_or(Value::Null, |deal| brief(deal.id, &deal.name))),
        ]),
    };
    page.extend(form_options(&user).await?);
    page.extend(tabs::props(KIND, lead.id).await?);
    Ok(inertia::render("leads/show", page))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<LeadForm>,
) -> laravel::Result<Redirect> {
    let custom = custom_fields::merge(KIND, None, input.custom_fields.as_ref()).await?;
    let lead = create!(Lead {
        custom_fields: custom,
        ..&input
    })
    .await?;
    audit::created(KIND, &lead, Some(user.id)).await?;
    duplicates::flash_created(KIND, &json!(lead), &name(&lead), &user).await?;

    Ok(redirect!(show, &lead))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut lead: Lead,
    Valid(input): Valid<LeadForm>,
) -> laravel::Result<Redirect> {
    let before = json!(lead);
    let custom = custom_fields::merge(KIND, lead.custom_fields.as_ref(), input.custom_fields.as_ref()).await?;
    update!(lead {
        custom_fields: custom,
        ..&input
    })
    .await?;
    audit::updated(KIND, &before, &lead, Some(user.id)).await?;
    crm::toast("success", tr(":name updated.", &[("name", &name(&lead))]))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut lead: Lead) -> laravel::Result<Redirect> {
    crm::ensure_visible(&user, lead.owner_id, lead.deleted_at).await?;
    update!(lead {
        deleted_at: laravel::now()
    })
    .await?;
    audit::deleted(KIND, lead.id, Some(user.id)).await?;
    crm::toast("success", tr(":name deleted.", &[("name", &name(&lead))]))?;

    Ok(redirect!(index))
}

/// The lead form's choices, and what the Convert dialog needs: accounts to convert into and open stages.
async fn form_options(user: &User) -> laravel::Result<Props> {
    Ok(props! {
        owners => options::owners(user).await?,
        statuses => choices(&LEAD_STATUSES),
        sources => choices(&LEAD_SOURCES),
        accounts => options::accounts(user).await?,
        stages => options::open_stages().await?,
    })
}

/// `full_name` is generated by the database, so it's stale on a model just written.
fn name(lead: &Lead) -> String {
    format!("{} {}", lead.first_name, lead.last_name)
}
