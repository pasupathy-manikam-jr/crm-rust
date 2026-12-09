//! `POST /mailboxes/{mailbox}/test`: try signing in and opening the folder.

use laravel::prelude::*;

use crate::crm;
use crate::i18n::tr;
use crate::models::Mailbox;
use crate::services::imap::ImapInbox;

pub async fn store(mailbox: Mailbox, inbox: Inject<ImapInbox>) -> laravel::Result<Redirect> {
    match inbox.test(&mailbox).await {
        Ok(()) => crm::toast("success", tr("Connected to :name.", &[("name", &mailbox.name)]))?,
        Err(error) => crm::toast(
            "error",
            tr("Couldn't connect: :error", &[("error", &error.to_string())]),
        )?,
    }

    Ok(Redirect::back())
}
