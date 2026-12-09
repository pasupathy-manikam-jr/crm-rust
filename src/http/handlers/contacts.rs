use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::{Value, json};

use crate::crm::list::{ListQuery, Listing, visible};
use crate::crm::options::{self, brief, person};
use crate::crm::rules::{self, Visible};
use crate::crm::{self, RecordType, audit, custom_fields, duplicates, tabs};
use crate::i18n::tr;
use crate::models::{Account, Contact, Contract, SupportCase, User};

const KIND: RecordType = RecordType::Contact;

const LISTING: Listing = Listing {
    kind: Some(KIND),
    searchable: &["first_name", "last_name", "email", "phone", "job_title"],
    sortable: &["last_name", "first_name", "created_at"],
    default_sort: "last_name",
    default_direction: "asc",
};

#[laravel::input(fills = Contact)]
pub struct ContactForm {
    #[validate(required, max_length(255))]
    pub first_name: String,
    #[validate(required, max_length(255))]
    pub last_name: String,
    #[validate(max_length(255))]
    pub job_title: Option<String>,
    #[validate(email, max_length(255))]
    pub email: Option<String>,
    #[validate(max_length(50))]
    pub phone: Option<String>,
    pub account_id: Option<u64>,
    #[validate(required)]
    pub owner_id: u64,
    #[fill(skip)]
    #[serde(default)]
    pub custom_fields: Option<custom_fields::Submitted>,
}

impl ValidatesRequest for ContactForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        rules::authorize_record(request, KIND).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user = rules::user(request).await?;
        let rules = rules.field(
            "account_id",
            [Rule::custom(Visible::of(
                RecordType::Account,
                &user,
                "Choose one of your accounts.",
            ))],
        );
        rules::record_form(KIND, request, rules).await
    }
}

pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let query = ListQuery::from_request(&request);
    let builder = visible(Contact::query(), &user)
        .await?
        .with(Contact::owner)
        .with(Contact::account);
    let (contacts, filters) = LISTING.paginate(&query, builder).await?;

    Ok(inertia::render(
        "contacts/index",
        props! {
            contacts => contacts.map(|contact| row(&contact)),
            csvFields => options::csv_fields(KIND).await?,
            filters => filters,
            owners => options::owners(&user).await?,
            accounts => options::accounts(&user).await?,
        },
    ))
}

pub async fn show(Authenticated(user): Authenticated<User>, contact: Contact) -> laravel::Result<Page> {
    crm::ensure_visible(&user, contact.owner_id, contact.deleted_at).await?;

    let support_cases = SupportCase::query()
        .filter(SupportCase::contact_id.eq(contact.id) & SupportCase::deleted_at.is_null())
        .order_by(db::raw!("resolved_at is not null"))
        .order_by(SupportCase::sla_due_at)
        .limit(20)
        .get()
        .await?;
    let contracts = Contract::query()
        .filter(Contract::contact_id.eq(contact.id) & Contract::deleted_at.is_null())
        .order_by(Contract::end_date.desc())
        .limit(20)
        .get()
        .await?;
    let owner = User::find(contact.owner_id).await?;
    let account = match contact.account_id {
        Some(id) => Account::find(id).await?.filter(|account| account.deleted_at.is_none()),
        None => None,
    };

    let mut page = props! {
        contact => crm::to_json(&contact, [
            ("owner", person(owner.as_ref())),
            ("account", account.map_or(Value::Null, |account| brief(account.id, &account.name))),
            ("support_cases", json!(support_cases)),
            ("contracts", json!(contracts)),
        ]),
        owners => options::owners(&user).await?,
        accounts => options::accounts(&user).await?,
    };
    page.extend(tabs::props(KIND, contact.id).await?);
    Ok(inertia::render("contacts/show", page))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ContactForm>,
) -> laravel::Result<Redirect> {
    let custom = custom_fields::merge(KIND, None, input.custom_fields.as_ref()).await?;
    let contact = create!(Contact {
        custom_fields: custom,
        ..&input
    })
    .await?;
    audit::created(KIND, &contact, Some(user.id)).await?;
    duplicates::flash_created(KIND, &json!(contact), &name(&contact), &user).await?;

    Ok(redirect!(show, &contact))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut contact: Contact,
    Valid(input): Valid<ContactForm>,
) -> laravel::Result<Redirect> {
    let before = json!(contact);
    let custom = custom_fields::merge(KIND, contact.custom_fields.as_ref(), input.custom_fields.as_ref()).await?;
    update!(contact {
        custom_fields: custom,
        ..&input
    })
    .await?;
    audit::updated(KIND, &before, &contact, Some(user.id)).await?;
    crm::toast("success", tr(":name updated.", &[("name", &name(&contact))]))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut contact: Contact) -> laravel::Result<Redirect> {
    crm::ensure_visible(&user, contact.owner_id, contact.deleted_at).await?;
    update!(contact {
        deleted_at: laravel::now()
    })
    .await?;
    audit::deleted(KIND, contact.id, Some(user.id)).await?;
    crm::toast("success", tr(":name deleted.", &[("name", &name(&contact))]))?;

    Ok(redirect!(index))
}

/// `full_name` is generated by the database, so it's stale on a model just written.
fn name(contact: &Contact) -> String {
    format!("{} {}", contact.first_name, contact.last_name)
}

fn row(contact: &Contact) -> Value {
    let account = contact
        .account
        .try_loaded()
        .and_then(Option::as_ref)
        .map_or(Value::Null, |account| brief(account.id, &account.name));
    crm::to_json(
        contact,
        [("owner", person(contact.owner.try_loaded())), ("account", account)],
    )
}
