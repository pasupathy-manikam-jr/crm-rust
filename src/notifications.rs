//! Notifications to users (PHP `App\Notifications`).

use laravel::mail::{Address, Message};
use laravel::notification;
use laravel::notification::ReceivesMail;
use laravel::prelude::*;

use crate::http::handlers::quotes;
use crate::i18n::t;
use crate::models::User;

impl ReceivesMail for User {
    fn mail_address(&self) -> Option<Address> {
        Some(Address::from(self))
    }
}

/// Approval traffic on a quote: "needs approval" to approvers, the decision to the owner.
pub struct QuoteApproval {
    pub quote_id: u64,
    pub subject: String,
    pub line: String,
}

#[notification]
impl QuoteApproval {
    fn mail(&self, _user: &User) -> laravel::Result<Message> {
        let url = route!(quotes::show, self.quote_id)?;
        Ok(Message::new()
            .subject(&self.subject)
            .text(format!("{}\n\n{}: {url}", self.line, t("Open the quote"))))
    }
}
