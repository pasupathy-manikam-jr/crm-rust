use laravel::console::{Console, command};

use crate::actions::mail;
use crate::models::Mailbox;

/// Read new email from active mailboxes into cases, timelines and draft quotes.
#[command("mail:sync")]
pub async fn sync_mailboxes(
    /// Only this mailbox id.
    #[arg(long)]
    mailbox: Option<u64>,
    console: &mut Console,
) -> laravel::Result<()> {
    let mailboxes = Mailbox::query()
        .filter(Mailbox::active.eq(true))
        .when_some(mailbox, |query, id| query.filter(Mailbox::id.eq(id)))
        .get()
        .await?;

    for mut mailbox in mailboxes {
        let filed = mail::sync(&mut mailbox).await?;
        let error = mailbox
            .last_error
            .as_deref()
            .map(|error| format!(" (error: {error})"))
            .unwrap_or_default();
        console.line(format!("{}: {filed} new{error}", mailbox.name));
    }
    Ok(())
}
