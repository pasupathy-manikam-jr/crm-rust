//! Contracts (PHP `ContractController`).

pub mod renewal;

use laravel::inertia::{self, Page, Props, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidatesRequest, ValidationRule};
use serde_json::{Value, json};

use crate::clock;
use crate::crm::list::{ListQuery, Listing, visible};
use crate::crm::options::{self, brief, choices, person};
use crate::crm::rules::{self, Visible, as_id};
use crate::crm::{self, RecordType, audit, custom_fields, tabs};
use crate::i18n::{t, tr};
use crate::models::{Account, Contact, Contract, Deal, Quote, User};

const KIND: RecordType = RecordType::Contract;

const LISTING: Listing = Listing {
    kind: Some(KIND),
    searchable: &["name"],
    sortable: &["name", "status", "start_date", "end_date", "value"],
    default_sort: "end_date",
    default_direction: "asc",
};

/// `status=expiring` shows active contracts ending within this many days.
const EXPIRING_DAYS: i64 = 60;

#[laravel::input(fills = Contract)]
pub struct ContractForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required)]
    pub account_id: u64,
    pub contact_id: Option<u64>,
    pub quote_id: Option<u64>,
    #[validate(required)]
    pub status: String,
    #[validate(required)]
    pub start_date: Date,
    #[validate(required, after(start_date))]
    pub end_date: Date,
    #[validate(required, min_value(0), max_value(999999999999))]
    pub value: Decimal,
    #[validate(max_length(5000))]
    pub renewal_terms: Option<String>,
    #[validate(required, min_value(0), max_value(365), label = "reminder days")]
    pub notice_days: u16,
    #[validate(required)]
    pub owner_id: u64,
    #[fill(skip)]
    #[serde(default)]
    pub custom_fields: Option<custom_fields::Submitted>,
}

impl ValidatesRequest for ContractForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        rules::authorize_record(request, KIND).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user = rules::user(request).await?;
        let rules = rules
            .field("status", [Rule::one_of(Contract::STATUSES)])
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
            )
            .field("quote_id", [Rule::custom(VisibleQuote(user.clone()))]);
        rules::record_form(KIND, request, rules).await
    }
}

/// Soonest end first. `status=expiring` shows active contracts ending within 60 days.
pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let query = ListQuery::from_request(&request);
    let status = query.get("status");
    let horizon = clock::today().checked_add(EXPIRING_DAYS.days())?;
    let builder = visible(Contract::query(), &user)
        .await?
        .with(Contract::owner)
        .with(Contract::account)
        .when(Contract::STATUSES.contains(&status), |builder| {
            builder.filter(Contract::status.eq(status))
        })
        .when(status == "expiring", |builder| {
            builder.filter(Contract::status.eq("active") & Contract::end_date.le(horizon))
        });
    let (contracts, mut filters) = LISTING.paginate(&query, builder).await?;
    filters.insert("status".to_owned(), json!(status));

    let mut page = props! {
        prefill => query.record_defaults(),
        contracts => contracts.map(|contract| row(&contract)),
        filters => filters,
    };
    page.extend(form_options(&user).await?);
    Ok(inertia::render("contracts/index", page))
}

pub async fn show(Authenticated(user): Authenticated<User>, contract: Contract) -> laravel::Result<Page> {
    crm::ensure_visible(&user, contract.owner_id, contract.deleted_at).await?;

    let owner = User::find(contract.owner_id).await?;
    let account = Account::find(contract.account_id)
        .await?
        .filter(|account| account.deleted_at.is_none());
    let contact = match contract.contact_id {
        Some(id) => Contact::find(id).await?.filter(|contact| contact.deleted_at.is_none()),
        None => None,
    };
    let quote = match contract.quote_id {
        Some(id) => Quote::find(id).await?.filter(|quote| quote.deleted_at.is_none()),
        None => None,
    };
    let renewal_deal = match contract.renewal_deal_id {
        Some(id) => Deal::find(id).await?.filter(|deal| deal.deleted_at.is_none()),
        None => None,
    };

    let mut page = props! {
        contract => crm::to_json(&contract, [
            ("owner", person(owner.as_ref())),
            ("account", account.map_or(Value::Null, |account| brief(account.id, &account.name))),
            ("contact", contact.map_or(Value::Null, |contact| json!({
                "id": contact.id, "first_name": contact.first_name, "last_name": contact.last_name, "email": contact.email,
            }))),
            ("quote", quote.map_or(Value::Null, |quote| json!({ "id": quote.id, "number": quote.number, "total": quote.total }))),
            ("renewal_deal", renewal_deal.map_or(Value::Null, |deal| brief(deal.id, &deal.name))),
        ]),
    };
    page.extend(form_options(&user).await?);
    page.extend(tabs::props(KIND, contract.id).await?);
    Ok(inertia::render("contracts/show", page))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ContractForm>,
) -> laravel::Result<Redirect> {
    let custom = custom_fields::merge(KIND, None, input.custom_fields.as_ref()).await?;
    let contract = create!(Contract {
        custom_fields: custom,
        ..&input
    })
    .await?;
    audit::created(KIND, &contract, Some(user.id)).await?;
    crm::toast("success", tr(":name added.", &[("name", &contract.name)]))?;

    Ok(redirect!(show, &contract))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut contract: Contract,
    Valid(input): Valid<ContractForm>,
) -> laravel::Result<Redirect> {
    let before = json!(contract);
    let custom = custom_fields::merge(KIND, contract.custom_fields.as_ref(), input.custom_fields.as_ref()).await?;
    update!(contract {
        custom_fields: custom,
        ..&input
    })
    .await?;
    audit::updated(KIND, &before, &contract, Some(user.id)).await?;
    crm::toast("success", tr(":name updated.", &[("name", &contract.name)]))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut contract: Contract) -> laravel::Result<Redirect> {
    crm::ensure_visible(&user, contract.owner_id, contract.deleted_at).await?;
    update!(contract {
        deleted_at: laravel::now()
    })
    .await?;
    audit::deleted(KIND, contract.id, Some(user.id)).await?;
    crm::toast("success", tr(":name deleted.", &[("name", &contract.name)]))?;

    Ok(redirect!(index))
}

async fn form_options(user: &User) -> laravel::Result<Props> {
    let quotes: Vec<Value> = visible(Quote::query(), user)
        .await?
        .order_by(Quote::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|quote| json!({ "value": quote.id.to_string(), "label": quote.number, "account_id": quote.account_id }))
        .collect();
    Ok(props! {
        owners => options::owners(user).await?,
        accounts => options::accounts(user).await?,
        contacts => options::contacts(user).await?,
        quotes => quotes,
        statuses => choices(&Contract::STATUSES),
    })
}

fn row(contract: &Contract) -> Value {
    let account = contract
        .account
        .try_loaded()
        .map_or(Value::Null, |account| brief(account.id, &account.name));
    crm::to_json(
        contract,
        [("owner", person(contract.owner.try_loaded())), ("account", account)],
    )
}

/// The id names a live quote the user can see (quotes aren't a `RecordType`).
struct VisibleQuote(User);

impl ValidationRule for VisibleQuote {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let quote = match field.value.and_then(as_id) {
            Some(id) => Quote::find(id).await?.filter(|quote| quote.deleted_at.is_none()),
            None => None,
        };
        match quote {
            Some(quote) if self.0.can_see_owner(quote.owner_id).await? => Ok(()),
            _ => Err(RuleError::invalid(t("Choose one of your quotes."))),
        }
    }
}
