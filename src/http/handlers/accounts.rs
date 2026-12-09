use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rules, ValidatesRequest};
use serde_json::{Value, json};

use crate::crm::list::{ListQuery, Listing, visible};
use crate::crm::options::{self, person};
use crate::crm::{self, RecordType, audit, custom_fields, duplicates, rules, tabs};
use crate::i18n::tr;
use crate::models::{Account, Contact, Contract, Deal, SupportCase, User};

const KIND: RecordType = RecordType::Account;

const LISTING: Listing = Listing {
    kind: Some(KIND),
    searchable: &["name", "email", "phone", "industry"],
    sortable: &["name", "industry", "created_at"],
    default_sort: "name",
    default_direction: "asc",
};

#[laravel::input(fills = Account)]
pub struct AccountForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(255))]
    pub industry: Option<String>,
    #[validate(url, max_length(255))]
    pub website: Option<String>,
    #[validate(max_length(50))]
    pub phone: Option<String>,
    #[validate(email, max_length(255))]
    pub email: Option<String>,
    #[validate(max_length(1000))]
    pub billing_address: Option<String>,
    #[validate(max_length(1000))]
    pub shipping_address: Option<String>,
    #[validate(required)]
    pub owner_id: u64,
    #[fill(skip)]
    #[serde(default)]
    pub custom_fields: Option<custom_fields::Submitted>,
}

impl ValidatesRequest for AccountForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        rules::authorize_record(request, KIND).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        rules::record_form(KIND, request, rules).await
    }
}

pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let query = ListQuery::from_request(&request);
    let builder = visible(Account::query(), &user)
        .await?
        .with(Account::owner)
        .with_count(Account::contacts.query(|contacts| contacts.filter(Contact::deleted_at.is_null())));
    let (accounts, filters) = LISTING.paginate(&query, builder).await?;

    Ok(inertia::render(
        "accounts/index",
        props! {
            accounts => accounts.map(|account| row(&account)),
            csvFields => options::csv_fields(KIND).await?,
            filters => filters,
            owners => options::owners(&user).await?,
        },
    ))
}

pub async fn show(Authenticated(user): Authenticated<User>, account: Account) -> laravel::Result<Page> {
    crm::ensure_visible(&user, account.owner_id, account.deleted_at).await?;

    let contacts: Vec<Value> = Contact::query()
        .with(Contact::owner)
        .filter(Contact::account_id.eq(account.id) & Contact::deleted_at.is_null())
        .order_by(Contact::last_name)
        .get()
        .await?
        .iter()
        .map(|contact| crm::to_json(contact, [("owner", person(contact.owner.try_loaded()))]))
        .collect();
    let deals: Vec<Value> = Deal::query()
        .with(Deal::stage)
        .filter(Deal::account_id.eq(account.id) & Deal::deleted_at.is_null())
        .order_by(Deal::created_at.desc())
        .order_by(Deal::id.desc())
        .get()
        .await?
        .iter()
        .map(|deal| {
            let stage = deal
                .stage
                .try_loaded()
                .map(|stage| json!({ "id": stage.id, "name": stage.name, "kind": stage.kind }));
            crm::to_json(deal, [("stage", json!(stage))])
        })
        .collect();
    let support_cases = SupportCase::query()
        .filter(SupportCase::account_id.eq(account.id) & SupportCase::deleted_at.is_null())
        .order_by(db::raw!("resolved_at is not null"))
        .order_by(SupportCase::sla_due_at)
        .limit(20)
        .get()
        .await?;
    let contracts = Contract::query()
        .filter(Contract::account_id.eq(account.id) & Contract::deleted_at.is_null())
        .order_by(Contract::end_date.desc())
        .limit(20)
        .get()
        .await?;
    let owner = User::find(account.owner_id).await?;

    let mut page = props! {
        account => crm::to_json(&account, [
            ("owner", person(owner.as_ref())),
            ("contacts", json!(contacts)),
            ("deals", json!(deals)),
            ("support_cases", json!(support_cases)),
            ("contracts", json!(contracts)),
        ]),
        owners => options::owners(&user).await?,
    };
    page.extend(tabs::props(KIND, account.id).await?);
    Ok(inertia::render("accounts/show", page))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<AccountForm>,
) -> laravel::Result<Redirect> {
    let custom = custom_fields::merge(KIND, None, input.custom_fields.as_ref()).await?;
    let account = create!(Account {
        custom_fields: custom,
        ..&input
    })
    .await?;
    audit::created(KIND, &account, Some(user.id)).await?;
    duplicates::flash_created(KIND, &json!(account), &account.name, &user).await?;

    Ok(redirect!(show, &account))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut account: Account,
    Valid(input): Valid<AccountForm>,
) -> laravel::Result<Redirect> {
    let before = json!(account);
    let custom = custom_fields::merge(KIND, account.custom_fields.as_ref(), input.custom_fields.as_ref()).await?;
    update!(account {
        custom_fields: custom,
        ..&input
    })
    .await?;
    audit::updated(KIND, &before, &account, Some(user.id)).await?;
    crm::toast("success", tr(":name updated.", &[("name", &account.name)]))?;

    Ok(Redirect::back())
}

/// Soft-deletes the account; its contacts stay, without an account.
pub async fn destroy(Authenticated(user): Authenticated<User>, mut account: Account) -> laravel::Result<Redirect> {
    crm::ensure_visible(&user, account.owner_id, account.deleted_at).await?;
    update!(account {
        deleted_at: laravel::now()
    })
    .await?;
    update!(Contact::query().filter(Contact::account_id.eq(account.id)) { account_id: None::<u64> }).await?;
    audit::deleted(KIND, account.id, Some(user.id)).await?;
    crm::toast("success", tr(":name deleted.", &[("name", &account.name)]))?;

    Ok(redirect!(index))
}

fn row(account: &Account) -> Value {
    let mut value = crm::to_json(account, [("owner", person(account.owner.try_loaded()))]);
    value["contacts_count"] = json!(account.contacts.count());
    value
}
