//! PHP `QuoteController`: quotes with their lines, numbered Q-<year>-<sequence>. A quote waiting for approval is
//! locked until a manager decides (`quotes::approval`).

pub mod approval;
pub mod status;

use laravel::db;
use laravel::inertia::{self, Page, Props, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidatesRequest, ValidationRule};
use serde_json::{Value, json};

use crate::crm::list::{ListQuery, Listing, visible};
use crate::crm::options::{self, brief, person};
use crate::crm::rules::{self, Visible};
use crate::crm::{self, RecordType};
use crate::i18n::{t, tr};
use crate::models::{Account, Contact, Deal, InboundEmail, Product, Quote, QuoteItem, User};

const LISTING: Listing = Listing {
    kind: None,
    searchable: &["number"],
    sortable: &["number", "total", "valid_until", "created_at"],
    default_sort: "created_at",
    default_direction: "desc",
};

#[laravel::input]
pub struct QuoteForm {
    pub account_id: Option<u64>,
    pub contact_id: Option<u64>,
    pub deal_id: Option<u64>,
    #[validate(date)]
    pub valid_until: Option<Date>,
    #[validate(max_length(5000))]
    pub notes: Option<String>,
    #[validate(required)]
    pub owner_id: u64,
    #[validate(required.message("Add at least one line."), max_items(200))]
    pub items: Vec<QuoteLine>,
}

#[laravel::input]
pub struct QuoteLine {
    #[validate(exists(Product::id))]
    pub product_id: Option<u64>,
    #[validate(required.message("Describe this line."), max_length(255))]
    pub description: String,
    #[validate(required, MoreThanZero, max_value(9999999), label = "quantity")]
    pub quantity: Decimal,
    #[validate(required, min_value(0), max_value(999_999_999_999.99), label = "price")]
    pub unit_price: Decimal,
    #[validate(min_value(0), max_value(100), label = "discount")]
    pub discount_percent: Option<Decimal>,
    #[validate(min_value(0), max_value(100), label = "tax")]
    pub tax_rate: Option<Decimal>,
}

impl ValidatesRequest for QuoteForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        authorize_quote(request).await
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
            )
            .field(
                "deal_id",
                [Rule::custom(Visible::of(
                    RecordType::Deal,
                    &user,
                    "Choose one of your deals.",
                ))],
            );
        rules::owner(rules, &user).await
    }
}

/// PHP's `gt:0`.
pub struct MoreThanZero;

impl ValidationRule for MoreThanZero {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let number = field.value.and_then(|value| match value.as_str() {
            Some(text) => text.trim().parse::<f64>().ok(),
            None => value.as_number().and_then(|number| number.as_f64()),
        });
        match number {
            Some(number) if number > 0.0 => Ok(()),
            _ => Err(RuleError::invalid(t("Quantity must be more than 0."))),
        }
    }
}

#[laravel::query]
pub struct NewQuote {
    pub deal: Option<u64>,
}

pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let query = ListQuery::from_request(&request);
    let status = Some(query.get("status")).filter(|status| Quote::STATUSES.contains(status));
    let builder = visible(Quote::query(), &user)
        .await?
        .with(Quote::owner)
        .with(Quote::account)
        .when_some(status, |builder, status| builder.filter(Quote::status.eq(status)));
    let (quotes, mut filters) = LISTING.paginate(&query, builder).await?;
    filters.insert("status".to_owned(), json!(status.unwrap_or_default()));

    Ok(inertia::render(
        "quotes/index",
        props! {
            quotes => quotes.map(|quote| row(&quote)),
            filters => filters,
            owners => options::owners(&user).await?,
            statuses => statuses(),
        },
    ))
}

/// A new quote, prefilled from a deal when started from one (`?deal=ID`).
pub async fn create(Authenticated(user): Authenticated<User>, Query(input): Query<NewQuote>) -> laravel::Result<Page> {
    let deal = match input.deal {
        Some(id) => Deal::find(id).await?.filter(|deal| deal.deleted_at.is_none()),
        None => None,
    };
    let deal = match deal {
        Some(deal) if user.can_see_owner(deal.owner_id).await? => Some(deal),
        _ => None,
    };

    let mut page = props! {
        quote => Value::Null,
        prefill => deal.map_or(Value::Null, |deal| json!({
            "deal_id": deal.id, "account_id": deal.account_id, "contact_id": deal.contact_id,
        })),
    };
    page.extend(form_options(&user).await?);
    Ok(inertia::render("quotes/form", page))
}

pub async fn store(
    Authenticated(_user): Authenticated<User>,
    Valid(input): Valid<QuoteForm>,
) -> laravel::Result<Redirect> {
    let quote = db::transaction(async |_| {
        let mut quote = create!(Quote {
            account_id: input.account_id,
            contact_id: input.contact_id,
            deal_id: input.deal_id,
            valid_until: input.valid_until,
            notes: input.notes.clone(),
            owner_id: input.owner_id,
        })
        .await?;
        sync_items(&mut quote, &input.items).await?;
        Ok(quote)
    })
    .await?;
    crm::toast("success", tr(":number created.", &[("number", &quote.number)]))?;

    Ok(redirect!(show, &quote))
}

pub async fn show(Authenticated(user): Authenticated<User>, quote: Quote) -> laravel::Result<Page> {
    crm::ensure_visible(&user, quote.owner_id, quote.deleted_at).await?;

    let account = match quote.account_id {
        Some(id) => {
            visible_to(
                &user,
                Account::find(id).await?.map(|a| (a.owner_id, a.deleted_at, json!(a))),
            )
            .await?
        }
        None => Value::Null,
    };
    let contact = match quote.contact_id {
        Some(id) => {
            visible_to(
                &user,
                Contact::find(id).await?.map(|c| (c.owner_id, c.deleted_at, json!(c))),
            )
            .await?
        }
        None => Value::Null,
    };
    let deal = match quote.deal_id {
        Some(id) => {
            let deal = Deal::find(id).await?;
            visible_to(&user, deal.map(|d| (d.owner_id, d.deleted_at, brief(d.id, &d.name)))).await?
        }
        None => Value::Null,
    };
    let owner = User::find(quote.owner_id).await?;
    let approver = match quote.approval_by {
        Some(id) => User::find(id).await?,
        None => None,
    };
    let can_approve = quote.is_locked() && quote.can_be_approved_by(&user).await?;

    Ok(inertia::render(
        "quotes/show",
        props! {
            quote => crm::to_json(&quote, [
                ("items", json!(items(quote.id).await?)),
                ("owner", person(owner.as_ref())),
                ("account", account),
                ("contact", contact),
                ("deal", deal),
                ("approver", person(approver.as_ref())),
            ]),
            canApprove => can_approve,
            sourceEmail => source_email(quote.id).await?,
            company => laravel::config().app.name.clone(),
            statuses => statuses(),
        },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, quote: Quote) -> laravel::Result<Page> {
    crm::ensure_visible(&user, quote.owner_id, quote.deleted_at).await?;
    ensure_unlocked(&quote)?;

    let mut page = props! {
        quote => crm::to_json(&quote, [("items", json!(items(quote.id).await?))]),
        prefill => Value::Null,
    };
    page.extend(form_options(&user).await?);
    Ok(inertia::render("quotes/form", page))
}

pub async fn update(
    Authenticated(_user): Authenticated<User>,
    mut quote: Quote,
    Valid(input): Valid<QuoteForm>,
) -> laravel::Result<Redirect> {
    ensure_unlocked(&quote)?;

    db::transaction(async |_| {
        // A changed quote needs a fresh decision, so approval rules look at it again.
        update!(quote {
            account_id: input.account_id,
            contact_id: input.contact_id,
            deal_id: input.deal_id,
            valid_until: input.valid_until,
            notes: input.notes.clone(),
            owner_id: input.owner_id,
            approval_decision: None::<String>,
            approval_note: None::<String>,
            approval_by: None::<u64>,
            approval_at: None::<laravel::time::Timestamp>,
        })
        .await?;
        sync_items(&mut quote, &input.items).await
    })
    .await?;
    crm::toast("success", tr(":number saved.", &[("number", &quote.number)]))?;

    Ok(redirect!(show, &quote))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut quote: Quote) -> laravel::Result<Redirect> {
    crm::ensure_visible(&user, quote.owner_id, quote.deleted_at).await?;
    update!(quote {
        deleted_at: laravel::now()
    })
    .await?;
    crm::toast("success", tr(":number deleted.", &[("number", &quote.number)]))?;

    Ok(redirect!(index))
}

/// On a quote's own route the quote must be one the user can see: a 404 before validation, as PHP's scoped route
/// binding gave.
async fn authorize_quote(request: &Request) -> laravel::Result<bool> {
    let Some(user) = request.user::<User>().await? else {
        return Ok(false);
    };
    if let Some(id) = request.route("quote") {
        let quote = match id.parse::<u64>() {
            Ok(id) => Quote::find(id).await?,
            Err(_) => None,
        };
        let visible = match quote {
            Some(quote) if quote.deleted_at.is_none() => user.can_see_owner(quote.owner_id).await?,
            _ => false,
        };
        laravel::abort_unless(visible, 404)?;
    }
    Ok(true)
}

fn ensure_unlocked(quote: &Quote) -> laravel::Result<()> {
    if quote.is_locked() {
        return Err(laravel::abort_with(403, t("This quote is waiting for approval.")));
    }
    Ok(())
}

/// Replaces the lines and recomputes every total in cents, rounding half up as PHP's `round` did.
pub(crate) async fn sync_items(quote: &mut Quote, lines: &[QuoteLine]) -> laravel::Result<()> {
    QuoteItem::query()
        .filter(QuoteItem::quote_id.eq(quote.id))
        .delete()
        .await?;

    let (mut gross, mut discount, mut tax) = (Decimal::default(), Decimal::default(), Decimal::default());
    for (index, line) in lines.iter().enumerate() {
        let discount_percent = line.discount_percent.clone().unwrap_or_default();
        let tax_rate = line.tax_rate.clone().unwrap_or_default();
        let line_gross = cents(line.quantity.clone() * &line.unit_price * Decimal::from(100));
        let line_discount = cents(line_gross.clone() * &discount_percent / Decimal::from(100));
        let line_net = line_gross.clone() - &line_discount;
        let line_tax = cents(line_net.clone() * &tax_rate / Decimal::from(100));

        create!(QuoteItem {
            quote_id: quote.id,
            product_id: line.product_id,
            position: u16::try_from(index + 1).unwrap_or(u16::MAX),
            description: line.description.as_str(),
            quantity: line.quantity.clone(),
            unit_price: line.unit_price.clone(),
            discount_percent,
            tax_rate,
            line_total: money(line_net),
        })
        .await?;

        gross += line_gross;
        discount += line_discount;
        tax += line_tax;
    }

    let total = gross.clone() - &discount + &tax;
    update!(quote {
        subtotal: money(gross),
        discount_total: money(discount),
        tax_total: money(tax),
        total: money(total),
    })
    .await
}

/// A non-negative amount of cents rounded half up to a whole cent.
fn cents(amount: Decimal) -> Decimal {
    (amount + Decimal::from(1) / Decimal::from(2)).with_scale(0)
}

fn money(cents: Decimal) -> Decimal {
    (cents / Decimal::from(100)).with_scale(2)
}

async fn items(quote_id: u64) -> laravel::Result<Vec<QuoteItem>> {
    QuoteItem::query()
        .filter(QuoteItem::quote_id.eq(quote_id))
        .order_by(QuoteItem::position)
        .get()
        .await
}

/// The inbound email a draft was made from.
async fn source_email(quote_id: u64) -> laravel::Result<Value> {
    let email = InboundEmail::query()
        .filter(InboundEmail::quote_id.eq(quote_id))
        .first()
        .await?;
    Ok(email.map_or(Value::Null, |email| {
        json!({
            "from_email": email.from_email,
            "from_name": email.from_name,
            "subject": email.subject,
            "body": email.body,
            "received_at": email.received_at,
        })
    }))
}

/// A related record's JSON when it is live and the user can see it, else null (PHP's scoped relations).
async fn visible_to(
    user: &User,
    record: Option<(u64, Option<laravel::time::Timestamp>, Value)>,
) -> laravel::Result<Value> {
    Ok(match record {
        Some((owner_id, None, value)) if user.can_see_owner(owner_id).await? => value,
        _ => Value::Null,
    })
}

/// PHP `QuoteStatus::options()`: labels are the value in words, `pending_approval` → "Pending approval".
pub(crate) fn statuses() -> Vec<Value> {
    Quote::STATUSES
        .iter()
        .map(|status| json!({ "value": status, "label": status_label(status) }))
        .collect()
}

pub fn status_label(status: &str) -> String {
    options::label(&status.replace('_', " "))
}

async fn form_options(user: &User) -> laravel::Result<Props> {
    let deals: Vec<Value> = visible(Deal::query(), user)
        .await?
        .order_by(Deal::name)
        .get()
        .await?
        .into_iter()
        .map(|deal| json!({ "value": deal.id.to_string(), "label": deal.name, "account_id": deal.account_id }))
        .collect();
    let products: Vec<Value> = Product::query()
        .filter(Product::active.eq(true))
        .order_by(Product::name)
        .get()
        .await?
        .into_iter()
        .map(|product| {
            json!({
                "id": product.id, "name": product.name, "sku": product.sku,
                "unit_price": product.unit_price, "tax_rate": product.tax_rate,
            })
        })
        .collect();

    Ok(props! {
        owners => options::owners(user).await?,
        accounts => options::accounts(user).await?,
        contacts => options::contacts(user).await?,
        deals => deals,
        products => products,
    })
}

fn row(quote: &Quote) -> Value {
    let account = quote
        .account
        .try_loaded()
        .and_then(Option::as_ref)
        .map_or(Value::Null, |account| brief(account.id, &account.name));
    crm::to_json(
        quote,
        [("owner", person(quote.owner.try_loaded())), ("account", account)],
    )
}
