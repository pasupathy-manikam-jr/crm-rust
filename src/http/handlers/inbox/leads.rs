//! `POST /inbox/{email}/lead`: make an unknown sender a lead (name from the From header), owned by the mailbox's
//! owner, with the email on its timeline.

use laravel::model::{create, update};
use laravel::prelude::*;

use crate::crm::{self, RecordType, audit};
use crate::http::handlers::leads;
use crate::i18n::{t, tr};
use crate::models::{Activity, InboundEmail, Lead, Mailbox, User};

pub async fn store(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let mut email = InboundEmail::find_or_fail(id).await?;
    if email.lead_id.is_some() || email.contact_id.is_some() {
        laravel::abort!(409, "{}", t("This sender is already linked."));
    }
    let mailbox = Mailbox::find_or_fail(email.mailbox_id).await?;

    let from = email.from_name.as_deref().map(str::trim).unwrap_or_default();
    let name = match from {
        "" => email.from_email.before("@"),
        name => name,
    };
    let first_name = Some(name.before(" ")).filter(|first| !first.is_empty()).unwrap_or(name);
    let last_name = if name.contains(' ') { name.after(" ") } else { "-" };
    let lead = create!(Lead {
        first_name: first_name.limit_with(100, ""),
        last_name: last_name.limit_with(100, ""),
        email: &email.from_email,
        source: "email",
        status: "new",
        owner_id: mailbox.owner_id,
    })
    .await?;
    audit::created(RecordType::Lead, &lead, Some(user.id)).await?;

    let subject = email.subject.as_deref().unwrap_or_default();
    create!(Activity {
        kind: "email",
        subject: format!("Email from {}: {subject}", email.from_email).limit_with(250, "…"),
        notes: email.body.as_deref().unwrap_or_default().limit_with(2000, "…"),
        due_at: email.received_at,
        done_at: email.received_at,
        owner_id: lead.owner_id,
        regarding_type: RecordType::Lead.alias(),
        regarding_id: lead.id,
    })
    .await?;
    update!(email {
        lead_id: lead.id,
        status: "matched",
    })
    .await?;
    crm::toast(
        "success",
        tr(
            ":name added as a lead.",
            &[("name", &format!("{} {}", lead.first_name, lead.last_name))],
        ),
    )?;

    Ok(Redirect::route(leads::show, &lead))
}
