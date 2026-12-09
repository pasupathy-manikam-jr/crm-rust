//! PHP `SyncMailbox` and `ProcessIncomingEmail`: read a mailbox's new messages and file each one.
//!
//! Filing an email: skip it if already imported, apply the domain filters, match the sender to a contact (else an
//! open lead), then
//!  - with "create cases": a reply (by In-Reply-To/References, or a C-YYYY-NNNN number in the subject) goes onto its
//!    case as a note, reopening it; anything else opens a case;
//!  - otherwise it's logged on the matched contact or lead's timeline;
//!  - with "draft quotes": matched emails are queued for Claude to read (`ExtractQuoteFromEmail`).

use std::path::Path;

use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;

use crate::crm::{RecordType, audit};
use crate::jobs::ExtractQuoteFromEmail;
use crate::models::{Activity, Attachment, Contact, InboundEmail, Lead, Mailbox, Note, SupportCase};
use crate::services::imap::{ImapInbox, IncomingMessage};

/// Attachments bigger than this are not saved.
const MAX_ATTACHMENT_BYTES: usize = 20 * 1024 * 1024;

/// How many new emails were filed. A failure (login, network) is kept on the mailbox for the admin page; messages
/// already filed stay filed.
pub async fn sync(mailbox: &mut Mailbox) -> laravel::Result<u64> {
    let inbox = laravel::resolve::<ImapInbox>().await?;
    let mut filed = 0;
    let mut last_uid = mailbox.last_uid;

    let outcome: laravel::Result<()> = async {
        for message in inbox.fetch(mailbox).await? {
            if process(mailbox, &message).await?.is_some() {
                filed += 1;
            }
            last_uid = Some(last_uid.unwrap_or(0).max(u64::from(message.uid)));
        }
        Ok(())
    }
    .await;
    let last_error = outcome.err().map(|error| {
        tracing::error!(%error, mailbox = mailbox.id, "Mailbox sync failed");
        error.to_string().limit_with(490, "…")
    });

    update!(mailbox {
        last_uid: last_uid,
        last_error: last_error,
        last_synced_at: laravel::now(),
    })
    .await?;
    Ok(filed)
}

/// File one email; `None` when it was imported before.
pub async fn process(mailbox: &Mailbox, message: &IncomingMessage) -> laravel::Result<Option<InboundEmail>> {
    if InboundEmail::query()
        .filter(InboundEmail::message_id.eq(&message.message_id))
        .exists()
        .await?
    {
        return Ok(None);
    }

    let accepted = !message.from_email.is_empty() && mailbox.accepts(&message.from_email);
    let contact = match accepted {
        true => {
            Contact::query()
                .filter(Contact::email.eq(&message.from_email) & Contact::deleted_at.is_null())
                .first()
                .await?
        }
        false => None,
    };
    let lead = match accepted && contact.is_none() {
        true => {
            Lead::query()
                .filter(Lead::email.eq(&message.from_email) & Lead::converted_at.is_null() & Lead::deleted_at.is_null())
                .first()
                .await?
        }
        false => None,
    };
    let status = match (accepted, contact.is_some() || lead.is_some()) {
        (false, _) => "ignored",
        (true, true) => "matched",
        (true, false) => "unmatched",
    };

    let mut email = create!(InboundEmail {
        mailbox_id: mailbox.id,
        message_id: &message.message_id,
        in_reply_to: message.in_reply_to.clone(),
        references: message.references.clone(),
        from_email: &message.from_email,
        from_name: message.from_name.clone(),
        subject: message.subject.as_ref().map(|subject| subject.limit_with(250, "…")),
        body: message.body.limit_with(60000, "…"),
        received_at: message.received_at,
        status: status,
        contact_id: contact.as_ref().map(|contact| contact.id),
        account_id: contact.as_ref().and_then(|contact| contact.account_id),
        lead_id: lead.as_ref().map(|lead| lead.id),
    })
    .await?;

    if !accepted {
        return Ok(Some(email));
    }

    if mailbox.create_cases {
        let case = file_on_case(mailbox, &mut email, contact.as_ref()).await?;
        save_attachments(&case, message).await?;
        log_activity(&email, RecordType::Case, case.id, case.owner_id).await?;
    } else if let Some(contact) = &contact {
        log_activity(&email, RecordType::Contact, contact.id, contact.owner_id).await?;
    } else if let Some(lead) = &lead {
        log_activity(&email, RecordType::Lead, lead.id, lead.owner_id).await?;
    }

    if mailbox.draft_quotes && email.status == "matched" {
        update!(email { ai_status: "pending" }).await?;
        ExtractQuoteFromEmail { email: email.clone() }.dispatch().await?;
    }

    Ok(Some(email))
}

async fn file_on_case(
    mailbox: &Mailbox,
    email: &mut InboundEmail,
    contact: Option<&Contact>,
) -> laravel::Result<SupportCase> {
    let case = match thread_case(email).await? {
        Some(mut case) => {
            let subject = email.subject.as_deref().unwrap_or_default();
            let body = email.body.as_deref().unwrap_or_default();
            create!(Note {
                notable_type: RecordType::Case.alias(),
                notable_id: case.id,
                body: format!("Email from {}: {subject}\n\n{body}", email.from_email).limit_with(20000, "…"),
            })
            .await?;
            if SupportCase::is_done(&case.status) {
                let before = serde_json::json!(case);
                update!(case { status: "open" }).await?;
                audit::updated(RecordType::Case, &before, &case, None).await?;
            }
            case
        }
        None => {
            let case = create!(SupportCase {
                subject: email
                    .subject
                    .clone()
                    .unwrap_or_else(|| format!("Email from {}", email.from_email)),
                description: email.body.as_deref().unwrap_or_default().limit_with(10000, "…"),
                account_id: contact.and_then(|contact| contact.account_id),
                contact_id: contact.map(|contact| contact.id),
                priority: "normal",
                status: "open",
                owner_id: contact.map_or(mailbox.owner_id, |contact| contact.owner_id),
            })
            .await?;
            audit::created(RecordType::Case, &case, None).await?;
            case
        }
    };

    update!(email {
        support_case_id: case.id
    })
    .await?;
    Ok(case)
}

/// The case an earlier email in this thread opened or joined, else one named by number in the subject
/// ("Re: [C-2026-0012] …").
async fn thread_case(email: &InboundEmail) -> laravel::Result<Option<SupportCase>> {
    let mut ids: Vec<String> = Vec::new();
    for id in [&email.in_reply_to, &email.references]
        .into_iter()
        .flatten()
        .flat_map(|ids| ids.split_whitespace())
        .map(|id| id.trim_matches(['<', '>', ' ']))
    {
        if !id.is_empty() && !ids.iter().any(|known| known == id) {
            ids.push(id.to_owned());
        }
    }

    let case_id = match ids.is_empty() {
        true => None,
        false => InboundEmail::query()
            .filter(InboundEmail::message_id.is_in(&ids) & InboundEmail::support_case_id.is_not_null())
            .order_by(InboundEmail::id.desc())
            .value(InboundEmail::support_case_id)
            .await?
            .flatten(),
    };
    let live = SupportCase::deleted_at.is_null();

    match (case_id, email.subject.as_deref().and_then(case_number)) {
        (Some(id), _) => SupportCase::query().filter(SupportCase::id.eq(id) & live).first().await,
        (None, Some(number)) => {
            SupportCase::query()
                .filter(SupportCase::number.eq(number) & live)
                .first()
                .await
        }
        (None, None) => Ok(None),
    }
}

/// The first whole-word `C-<4 digits>-<4 or more digits>` in the subject.
fn case_number(subject: &str) -> Option<&str> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    subject.match_indices("C-").find_map(|(start, _)| {
        if subject[..start].chars().next_back().is_some_and(word) {
            return None;
        }
        let rest = &subject[start + 2..];
        let year = rest
            .get(..5)
            .filter(|year| year.ends_with('-') && year[..4].bytes().all(|byte| byte.is_ascii_digit()))?;
        let digits = rest[year.len()..].bytes().take_while(u8::is_ascii_digit).count();
        let end = start + 2 + year.len() + digits;
        (digits >= 4 && !subject[end..].chars().next().is_some_and(word)).then(|| &subject[start..end])
    })
}

async fn save_attachments(case: &SupportCase, message: &IncomingMessage) -> laravel::Result<()> {
    for file in &message.attachments {
        if file.content.len() > MAX_ATTACHMENT_BYTES {
            continue;
        }

        let base = Path::new(&file.name)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("attachment");
        let name = base.limit_with(200, "");
        let path = Path::new(&name);
        let stem = path.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .filter(|extension| !extension.is_empty())
            .map_or_else(|| "bin".to_owned(), str::to_lowercase);
        let stored = format!("attachments/case/{}-{}.{extension}", laravel::str::uuid(), stem.slug());
        storage::disk("local")?.put(&stored, file.content.clone()).await?;

        create!(Attachment {
            attachable_type: RecordType::Case.alias(),
            attachable_id: case.id,
            name: name.as_str(),
            path: stored,
            mime_type: file.mime.clone(),
            size: file.content.len() as u64,
        })
        .await?;
    }
    Ok(())
}

/// A done email activity on the record's timeline, like emails sent from the CRM.
async fn log_activity(email: &InboundEmail, kind: RecordType, id: u64, owner_id: u64) -> laravel::Result<()> {
    let subject = email.subject.as_deref().unwrap_or_default();
    create!(Activity {
        kind: "email",
        subject: format!("Email from {}: {subject}", email.from_email).limit_with(250, "…"),
        notes: email.body.as_deref().unwrap_or_default().limit_with(2000, "…"),
        due_at: email.received_at,
        done_at: email.received_at,
        owner_id: owner_id,
        regarding_type: kind.alias(),
        regarding_id: id,
    })
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::case_number;

    #[test]
    fn case_numbers_are_found_in_subjects() {
        assert_eq!(case_number("Re: [C-2026-0012] update"), Some("C-2026-0012"));
        assert_eq!(case_number("C-2026-12345 again"), Some("C-2026-12345"));
        assert_eq!(case_number("XC-2026-0012"), None);
        assert_eq!(case_number("C-2026-012"), None);
        assert_eq!(case_number("C-2026-0012a"), None);
        assert_eq!(case_number("Tracker offline"), None);
    }
}
