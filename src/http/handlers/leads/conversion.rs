//! Converting a lead (PHP `ConvertLeadController` and the `ConvertLead` action): an account (new or existing), a
//! contact and optionally a deal, all owned by the lead's owner, in one transaction.

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};

use crate::crm::rules::{self, Visible};
use crate::crm::{self, RecordType, audit};
use crate::http::handlers::{accounts, deals};
use crate::i18n::{t, tr};
use crate::models::{Account, Contact, Deal, Lead, Stage, User};

/// PHP excluded the fields the chosen options don't use, then required them plainly, hence the plain messages.
#[laravel::input]
pub struct Conversion {
    #[validate(required, one_of("new", "existing"))]
    pub account_mode: String,
    #[validate(required_if(account_mode, "new").message("The :attribute field is required."), max_length(255), label = "account name")]
    pub account_name: Option<String>,
    #[validate(required_if(account_mode, "existing").message("The :attribute field is required."))]
    pub account_id: Option<u64>,
    /// A checkbox: "on" when ticked, absent otherwise.
    pub create_deal: Option<String>,
    #[validate(required_if_accepted(create_deal).message("The :attribute field is required."), max_length(255), label = "deal name")]
    pub deal_name: Option<String>,
    #[validate(
        required_if_accepted(create_deal).message("The :attribute field is required."),
        min_value(0),
        max_value(999999999999.99),
        label = "amount"
    )]
    pub deal_amount: Option<Decimal>,
    #[validate(required_if_accepted(create_deal).message("The :attribute field is required."), exists(Stage::id), label = "stage")]
    pub stage_id: Option<u64>,
}

impl Conversion {
    fn creates_deal(&self) -> bool {
        matches!(self.create_deal.as_deref(), Some("1" | "true" | "on" | "yes"))
    }
}

impl ValidatesRequest for Conversion {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        rules::authorize_record(request, RecordType::Lead).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        if self.account_mode != "existing" {
            return Ok(rules);
        }
        let user = rules::user(request).await?;
        Ok(rules.field(
            "account_id",
            [Rule::custom(Visible::of(
                RecordType::Account,
                &user,
                "Choose one of your accounts.",
            ))],
        ))
    }
}

/// Converts the lead, then opens the deal it produced (or its account).
pub async fn store(
    Authenticated(user): Authenticated<User>,
    lead: Lead,
    Valid(input): Valid<Conversion>,
) -> laravel::Result<Redirect> {
    let Some(lead) = convert(lead.id, &input, user.id).await? else {
        crm::toast("error", t("This lead was already converted."))?;
        return Ok(Redirect::back());
    };
    crm::toast(
        "success",
        tr(
            ":name converted.",
            &[("name", &format!("{} {}", lead.first_name, lead.last_name))],
        ),
    )?;

    Ok(match (lead.converted_deal_id, lead.converted_account_id) {
        (Some(deal), _) => redirect!(deals::show, deal),
        (None, account) => redirect!(accounts::show, account.unwrap_or_default()),
    })
}

/// `None` when the lead was already converted. The lead is re-read with a row lock so two clicks can't convert it
/// twice.
async fn convert(id: u64, input: &Conversion, user_id: u64) -> laravel::Result<Option<Lead>> {
    db::transaction(async |_| {
        let mut lead = Lead::query()
            .filter(Lead::id.eq(id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        if lead.is_converted() {
            return Ok(None);
        }

        let account = match input.account_id.filter(|_| input.account_mode == "existing") {
            Some(account_id) => Account::find_or_fail(account_id).await?,
            None => {
                let name = input.account_name.clone().unwrap_or_default();
                let account = create!(Account {
                    name,
                    phone: lead.phone.clone(),
                    owner_id: lead.owner_id
                })
                .await?;
                audit::created(RecordType::Account, &account, Some(user_id)).await?;
                account
            }
        };

        let contact = create!(Contact {
            first_name: lead.first_name.clone(),
            last_name: lead.last_name.clone(),
            job_title: lead.job_title.clone(),
            email: lead.email.clone(),
            phone: lead.phone.clone(),
            account_id: account.id,
            owner_id: lead.owner_id,
        })
        .await?;
        audit::created(RecordType::Contact, &contact, Some(user_id)).await?;

        let deal = match (input.creates_deal(), input.stage_id) {
            (true, Some(stage_id)) => {
                let deal = create!(Deal {
                    name: input.deal_name.clone().unwrap_or_default(),
                    amount: input.deal_amount.clone().unwrap_or_default(),
                    stage_id,
                    account_id: account.id,
                    contact_id: contact.id,
                    owner_id: lead.owner_id,
                })
                .await?;
                audit::created(RecordType::Deal, &deal, Some(user_id)).await?;
                Some(deal)
            }
            _ => None,
        };

        let before = serde_json::json!(lead);
        update!(lead {
            status: "converted",
            converted_at: laravel::now(),
            converted_account_id: account.id,
            converted_contact_id: contact.id,
            converted_deal_id: deal.map(|deal| deal.id),
        })
        .await?;
        audit::updated(RecordType::Lead, &before, &lead, Some(user_id)).await?;
        Ok(Some(lead))
    })
    .await
}
