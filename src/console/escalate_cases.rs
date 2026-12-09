use laravel::console::{Console, command};
use laravel::mail::{self, Message};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::clock;
use crate::crm::options::label;
use crate::crm::{RecordType, audit};
use crate::http::handlers::cases;
use crate::i18n::{self, t, tr};
use crate::models::{SupportCase, User};

/// Mark open cases past their SLA as escalated and notify the owner and team managers.
#[command("cases:escalate")]
pub async fn escalate_cases(console: &mut Console) -> laravel::Result<()> {
    let breached = SupportCase::query()
        .filter(SupportCase::breached() & SupportCase::escalated_at.is_null())
        .with(SupportCase::owner)
        .get()
        .await?;
    let mut count = 0;

    for mut case in breached {
        let before = json!(case);
        update!(case {
            escalated_at: laravel::now()
        })
        .await?;
        audit::updated(RecordType::Case, &before, &case, None).await?;

        if let Some(owner) = case.owner.try_loaded() {
            let managers = match owner.team_id {
                Some(team) => {
                    User::query()
                        .filter(User::role.eq("sales-manager") & User::team_id.eq(team) & User::id.ne(owner.id))
                        .get()
                        .await?
                }
                None => Vec::new(),
            };
            for recipient in std::iter::once(owner).chain(&managers) {
                notify(&case, owner, recipient).await?;
            }
        }
        count += 1;
    }

    console.info(format!("Escalated {count} case(s)."));
    Ok(())
}

/// PHP `CaseEscalated`, in the recipient's language.
async fn notify(case: &SupportCase, owner: &User, recipient: &User) -> laravel::Result<()> {
    let previous = i18n::current();
    i18n::set_current(
        recipient
            .locale
            .as_deref()
            .filter(|locale| i18n::is_supported(locale))
            .unwrap_or("en"),
    );
    let due = case
        .sla_due_at
        .in_tz(&clock::tz())?
        .strftime("%-d %b %Y, %-I:%M %P")
        .to_string();
    let message = Message::new()
        .subject(tr(
            "SLA missed: :number :subject",
            &[("number", &case.number), ("subject", &case.subject)],
        ))
        .text(format!(
            "{}\n\n{}\n\n{}: {}",
            tr(
                "Case :number (:priority priority) was due to be resolved by :due and is still :status.",
                &[
                    ("number", &case.number),
                    ("priority", &label(&case.priority)),
                    ("due", &due),
                    ("status", &label(&case.status).to_lowercase()),
                ],
            ),
            tr("Owner: :name", &[("name", &owner.name)]),
            t("Open the case"),
            route!(cases::show, case.id)?,
        ));
    i18n::set_current(&previous);

    mail::to(recipient).send(message).await?;
    Ok(())
}
