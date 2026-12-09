//! PHP `MailboxController` and `MailboxRequest` (`can:manage-users`): the IMAP mailboxes `mail:sync` reads.

pub mod connection;
pub mod sync;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::{Value, json};

use crate::config::services::Anthropic;
use crate::crm::{self, options::person};
use crate::i18n::{t, tr};
use crate::models::{InboundEmail, Mailbox, User};

/// The checkboxes come as "1" / "0"; a blank password keeps the saved one when editing.
#[laravel::input]
pub struct MailboxForm {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, max_length(255), regex(r"\A[A-Za-z0-9.-]+\z"), label = "IMAP server")]
    host: String,
    #[validate(required, min_value(1), max_value(65535))]
    port: u32,
    #[validate(required, one_of("ssl", "tls", "none"))]
    encryption: String,
    #[validate(required, max_length(255))]
    username: String,
    #[validate(max_length(500))]
    password: Option<String>,
    #[validate(required, max_length(255))]
    folder: String,
    create_cases: Option<String>,
    draft_quotes: Option<String>,
    #[validate(required, exists(User::id), label = "owner")]
    owner_id: u64,
    #[validate(max_length(5000))]
    allowed_domains: Option<String>,
    #[validate(max_length(5000))]
    blocked_domains: Option<String>,
    active: Option<String>,
}

impl ValidatesRequest for MailboxForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(match request.route("mailbox") {
            Some(_) => rules,
            None => rules.field("password", [Rule::required()]),
        })
    }
}

fn checked(value: &Option<String>) -> bool {
    value.as_deref() == Some("1")
}

pub async fn index() -> laravel::Result<Page> {
    let mut mailboxes = Vec::new();
    for mailbox in Mailbox::query()
        .with(Mailbox::owner)
        .order_by(Mailbox::name)
        .get()
        .await?
    {
        let emails = InboundEmail::query()
            .filter(InboundEmail::mailbox_id.eq(mailbox.id))
            .count()
            .await?;
        mailboxes.push(crm::to_json(
            &mailbox,
            [
                ("owner", person(mailbox.owner.try_loaded())),
                ("emails_count", json!(emails)),
            ],
        ));
    }
    let owners: Vec<Value> = User::query()
        .order_by(User::name)
        .get()
        .await?
        .iter()
        .map(|user| json!({ "value": user.id.to_string(), "label": user.name }))
        .collect();

    Ok(inertia::render(
        "mailboxes/index",
        props! {
            mailboxes => mailboxes,
            owners => owners,
            aiReady => Anthropic::current().api_key().is_some(),
        },
    ))
}

pub async fn store(Valid(input): Valid<MailboxForm>) -> laravel::Result<Redirect> {
    create!(Mailbox {
        name: &input.name,
        host: &input.host,
        port: u16::try_from(input.port).unwrap_or(993),
        encryption: &input.encryption,
        username: &input.username,
        password: input.password.clone().unwrap_or_default(),
        folder: &input.folder,
        create_cases: checked(&input.create_cases),
        draft_quotes: checked(&input.draft_quotes),
        owner_id: input.owner_id,
        allowed_domains: input.allowed_domains.clone(),
        blocked_domains: input.blocked_domains.clone(),
        active: checked(&input.active),
    })
    .await?;
    crm::toast("success", t("Mailbox added. Test the connection, then turn it on."))?;

    Ok(Redirect::back())
}

pub async fn update(mut mailbox: Mailbox, Valid(input): Valid<MailboxForm>) -> laravel::Result<Redirect> {
    update!(mailbox {
        name: &input.name,
        host: &input.host,
        port: u16::try_from(input.port).unwrap_or(993),
        encryption: &input.encryption,
        username: &input.username,
        folder: &input.folder,
        create_cases: checked(&input.create_cases),
        draft_quotes: checked(&input.draft_quotes),
        owner_id: input.owner_id,
        allowed_domains: input.allowed_domains.clone(),
        blocked_domains: input.blocked_domains.clone(),
        active: checked(&input.active),
    })
    .await?;
    if let Some(password) = &input.password {
        update!(mailbox { password: password }).await?;
    }
    crm::toast("success", tr(":name saved.", &[("name", &mailbox.name)]))?;

    Ok(Redirect::back())
}

pub async fn destroy(mailbox: Mailbox) -> laravel::Result<Redirect> {
    let name = mailbox.name.clone();
    mailbox.delete().await?;
    crm::toast(
        "success",
        tr(
            ":name deleted with its imported emails. Cases and quotes made from them stay.",
            &[("name", &name)],
        ),
    )?;

    Ok(Redirect::back())
}
