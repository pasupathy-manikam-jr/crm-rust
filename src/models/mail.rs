//! IMAP mailboxes the CRM reads (`mail:sync`) and the emails read from them.

use laravel::crypt::Encrypted;
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{Contact, Lead, Quote, SupportCase, User};

/// Emails can open and continue cases (`create_cases`) and be turned into draft quotes (`draft_quotes`). The
/// password is stored as PHP's `encrypted` cast stores it.
#[model]
pub struct Mailbox {
    pub id: u64,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub encryption: String,
    pub username: String,
    #[serde(skip)]
    pub password: Encrypted<String>,
    pub folder: String,
    #[default]
    pub create_cases: bool,
    #[default]
    pub draft_quotes: bool,
    pub owner_id: u64,
    pub allowed_domains: Option<String>,
    pub blocked_domains: Option<String>,
    #[default]
    pub active: bool,
    pub last_uid: Option<u64>,
    pub last_synced_at: Option<Timestamp>,
    pub last_error: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub owner: BelongsTo<User>,
}

impl Mailbox {
    /// Whether mail from this address passes the allow/block lists (domains, one per line or comma separated).
    pub fn accepts(&self, email: &str) -> bool {
        accepts(email, self.allowed_domains.as_deref(), self.blocked_domains.as_deref())
    }
}

pub fn accepts(email: &str, allowed: Option<&str>, blocked: Option<&str>) -> bool {
    let domain = email.split_once('@').map_or(email, |(_, domain)| domain).to_lowercase();
    let list = |text: Option<&str>| -> Vec<String> {
        text.unwrap_or_default()
            .split(|c: char| c.is_whitespace() || c == ',')
            .map(|item| item.trim_matches([' ', '\t', '@']).to_lowercase())
            .filter(|item| !item.is_empty())
            .collect()
    };
    let allowed = list(allowed);

    !list(blocked).contains(&domain) && (allowed.is_empty() || allowed.contains(&domain))
}

/// An email read from a mailbox, what it was matched to, and the quote-extraction outcome with its AI usage.
#[model]
pub struct InboundEmail {
    pub id: u64,
    pub mailbox_id: u64,
    pub message_id: String,
    pub in_reply_to: Option<String>,
    pub references: Option<String>,
    pub from_email: String,
    pub from_name: Option<String>,
    pub subject: Option<String>,
    pub body: Option<String>,
    pub received_at: Timestamp,
    /// `matched`, `unmatched` or `ignored`.
    pub status: String,
    pub contact_id: Option<u64>,
    pub account_id: Option<u64>,
    pub lead_id: Option<u64>,
    pub support_case_id: Option<u64>,
    pub quote_id: Option<u64>,
    /// `pending`, `drafted`, `not_quote`, `failed` or `skipped`.
    pub ai_status: Option<String>,
    pub ai_confidence: Option<Decimal>,
    pub ai_input_tokens: Option<u32>,
    pub ai_output_tokens: Option<u32>,
    pub ai_cost: Option<Decimal>,
    pub ai_error: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub mailbox: BelongsTo<Mailbox>,
    #[belongs_to]
    pub contact: BelongsTo<Option<Contact>>,
    #[belongs_to]
    pub lead: BelongsTo<Option<Lead>>,
    #[belongs_to]
    pub support_case: BelongsTo<Option<SupportCase>>,
    #[belongs_to]
    pub quote: BelongsTo<Option<Quote>>,
}

#[cfg(test)]
mod tests {
    use super::accepts;

    #[test]
    fn domain_lists() {
        let allowed = Some("acme.test, @Partner.test");
        let blocked = Some("bad.acme.test");

        assert!(accepts("a@acme.test", allowed, blocked));
        assert!(accepts("b@partner.test", allowed, blocked));
        assert!(!accepts("c@other.test", allowed, blocked));
        assert!(!accepts("d@bad.acme.test", None, blocked));
        assert!(accepts("e@any.test", None, Some("spam.test\n")));
    }
}
