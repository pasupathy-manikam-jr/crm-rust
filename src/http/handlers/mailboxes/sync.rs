//! `POST /mailboxes/{mailbox}/sync`: read the mailbox now instead of waiting for `mail:sync`.

use laravel::prelude::*;

use crate::actions::mail;
use crate::crm;
use crate::i18n::tr;
use crate::models::Mailbox;

pub async fn store(mut mailbox: Mailbox) -> laravel::Result<Redirect> {
    let filed = mail::sync(&mut mailbox).await?.to_string();

    match &mailbox.last_error {
        None => crm::toast(
            "success",
            tr(
                ":name: :filed new email(s).",
                &[("name", &mailbox.name), ("filed", &filed)],
            ),
        )?,
        Some(error) => crm::toast(
            "error",
            tr(":name: :error", &[("name", &mailbox.name), ("error", error)]),
        )?,
    }

    Ok(Redirect::back())
}
