pub mod stage;

use laravel::db;
use laravel::inertia::{self, Page, Props, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::{Value, json};

use crate::crm::list::{ListQuery, Listing, visible};
use crate::crm::options::{self, brief, person};
use crate::crm::rules::{self, Visible};
use crate::crm::{self, RecordType, audit, custom_fields, tabs};
use crate::i18n::tr;
use crate::models::{Account, Contact, Deal, Stage, User};

const KIND: RecordType = RecordType::Deal;

const LISTING: Listing = Listing {
    kind: Some(KIND),
    searchable: &["name"],
    sortable: &["name", "amount", "expected_close_date", "created_at"],
    default_sort: "expected_close_date",
    default_direction: "asc",
};

/// Closed deals drop off the board after this many days; the list view keeps them all.
const BOARD_CLOSED_DAYS: i64 = 90;

#[laravel::input(fills = Deal)]
pub struct DealForm {
    #[validate(required, max_length(255))]
    pub name: String,
    pub account_id: Option<u64>,
    pub contact_id: Option<u64>,
    #[validate(required, exists(Stage::id))]
    pub stage_id: u64,
    #[validate(required, min_value(0), max_value(999999999999.99))]
    pub amount: Decimal,
    #[validate(date)]
    pub expected_close_date: Option<Date>,
    #[validate(required)]
    pub owner_id: u64,
    #[fill(skip)]
    #[serde(default)]
    pub custom_fields: Option<custom_fields::Submitted>,
}

impl ValidatesRequest for DealForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        rules::authorize_record(request, KIND).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user = rules::user(request).await?;
        let rules = rules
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

/// The pipeline as a board (one column per stage) or as a sortable list.
pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let query = ListQuery::from_request(&request);
    let board = query.get("view") != "list";
    let builder = visible(Deal::query(), &user)
        .await?
        .with(Deal::owner)
        .with(Deal::account)
        .with(Deal::stage);

    let (deals, mut filters) = if board {
        let search = query.get("search");
        let since = laravel::now()
            .timestamp()
            .checked_sub((BOARD_CLOSED_DAYS * 24).hours())?;
        let deals: Vec<Value> = builder
            .when(!search.is_empty(), |builder| {
                builder.filter(Deal::name.contains(search))
            })
            .when_some(query.owner_id(), |builder, owner| {
                builder.filter(Deal::owner_id.eq(owner))
            })
            .filter(Deal::closed_at.is_null() | Deal::closed_at.ge(since))
            .order_by(db::raw!("expected_close_date is null"))
            .order_by(Deal::expected_close_date)
            .get()
            .await?
            .iter()
            .map(row)
            .collect();
        let filters = json!({ "search": search, "owner": query.get("owner"), "sort": "", "direction": "" });
        (json!(deals), filters.as_object().cloned().unwrap_or_default())
    } else {
        let (deals, filters) = LISTING.paginate(&query, builder).await?;
        (json!(deals.map(|deal| row(&deal))), filters)
    };
    filters.insert("view".to_owned(), json!(if board { "" } else { "list" }));

    let mut page = props! {
        view => if board { "board" } else { "list" },
        deals => deals,
        filters => filters,
    };
    page.extend(form_options(&user).await?);
    Ok(inertia::render("deals/index", page))
}

pub async fn show(Authenticated(user): Authenticated<User>, deal: Deal) -> laravel::Result<Page> {
    crm::ensure_visible(&user, deal.owner_id, deal.deleted_at).await?;

    let owner = User::find(deal.owner_id).await?;
    let account = match deal.account_id {
        Some(id) => Account::find(id).await?.filter(|account| account.deleted_at.is_none()),
        None => None,
    };
    let contact = match deal.contact_id {
        Some(id) => Contact::find(id).await?.filter(|contact| contact.deleted_at.is_none()),
        None => None,
    };
    let stage = Stage::find(deal.stage_id).await?;

    let mut page = props! {
        deal => crm::to_json(&deal, [
            ("owner", person(owner.as_ref())),
            ("account", account.map_or(Value::Null, |account| brief(account.id, &account.name))),
            ("contact", contact.map_or(Value::Null, |contact| json!({
                "id": contact.id, "first_name": contact.first_name, "last_name": contact.last_name, "email": contact.email,
            }))),
            ("stage", json!(stage)),
        ]),
    };
    page.extend(form_options(&user).await?);
    page.extend(tabs::props(KIND, deal.id).await?);
    Ok(inertia::render("deals/show", page))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<DealForm>,
) -> laravel::Result<Redirect> {
    let custom = custom_fields::merge(KIND, None, input.custom_fields.as_ref()).await?;
    let deal = create!(Deal {
        custom_fields: custom,
        ..&input
    })
    .await?;
    audit::created(KIND, &deal, Some(user.id)).await?;
    crm::toast("success", tr(":name added.", &[("name", &deal.name)]))?;

    Ok(redirect!(show, &deal))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut deal: Deal,
    Valid(input): Valid<DealForm>,
) -> laravel::Result<Redirect> {
    let before = json!(deal);
    let custom = custom_fields::merge(KIND, deal.custom_fields.as_ref(), input.custom_fields.as_ref()).await?;
    update!(deal {
        custom_fields: custom,
        ..&input
    })
    .await?;
    audit::updated(KIND, &before, &deal, Some(user.id)).await?;
    crm::toast("success", tr(":name updated.", &[("name", &deal.name)]))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut deal: Deal) -> laravel::Result<Redirect> {
    crm::ensure_visible(&user, deal.owner_id, deal.deleted_at).await?;
    update!(deal {
        deleted_at: laravel::now()
    })
    .await?;
    audit::deleted(KIND, deal.id, Some(user.id)).await?;
    crm::toast("success", tr(":name deleted.", &[("name", &deal.name)]))?;

    Ok(redirect!(index))
}

async fn form_options(user: &User) -> laravel::Result<Props> {
    Ok(props! {
        stages => Stage::query().order_by(Stage::position).get().await?.into_iter().map(|stage| json!({
            "id": stage.id, "name": stage.name, "probability": stage.probability, "kind": stage.kind,
        })).collect::<Vec<_>>(),
        owners => options::owners(user).await?,
        accounts => options::accounts(user).await?,
        contacts => options::contacts(user).await?,
    })
}

fn row(deal: &Deal) -> Value {
    let account = deal
        .account
        .try_loaded()
        .and_then(Option::as_ref)
        .map_or(Value::Null, |account| brief(account.id, &account.name));
    let stage = deal.stage.try_loaded().map_or(
        Value::Null,
        |stage| json!({ "id": stage.id, "name": stage.name, "kind": stage.kind }),
    );
    crm::to_json(
        deal,
        [
            ("owner", person(deal.owner.try_loaded())),
            ("account", account),
            ("stage", stage),
        ],
    )
}
