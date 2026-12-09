//! Sending an email from a record, logged on the record as a done "Email" activity.

use laravel::mail::{self, Address, Message};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Rules, ValidatesRequest, invalid};

use crate::crm::{self, rules};
use crate::i18n::{t, tr};
use crate::models::{Activity, User};

#[laravel::input]
pub struct NewEmail {
    #[validate(required)]
    pub regarding_type: String,
    #[validate(required)]
    pub regarding_id: u64,
    #[validate(required, email, max_length(255), label = "recipient")]
    pub to: String,
    #[validate(email, max_length(255))]
    pub cc: Option<String>,
    #[validate(required, max_length(200))]
    pub subject: String,
    #[validate(required, max_length(20000), label = "message")]
    pub body: String,
}

impl ValidatesRequest for NewEmail {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user = rules::user(request).await?;
        Ok(rules::reference(rules, "regarding_type", "regarding_id", &user))
    }
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewEmail>,
) -> laravel::Result<Redirect> {
    let message = Message::new()
        .from(Address::new(laravel::config().mail.from.email()).with_name(&user.name))
        .reply_to(Address::new(&user.email).with_name(&user.name))
        .subject(&input.subject)
        .text(format!("{}\n\n--\n{}\n{}", input.body, user.name, user.email));
    let sent = match &input.cc {
        Some(cc) => mail::to(input.to.as_str()).cc(cc.as_str()).send(message).await,
        None => mail::to(input.to.as_str()).send(message).await,
    };
    if let Err(error) = sent {
        tracing::error!(%error, "Record email failed");
        invalid!(to => t("The email couldn’t be sent. Check the mail settings, then try again."));
    }

    let cc = input.cc.as_deref().map(|cc| format!("\nCc: {cc}")).unwrap_or_default();
    create!(Activity {
        kind: "email",
        subject: input.subject.as_str(),
        notes: format!("To: {}{cc}\n\n{}", input.to, input.body),
        regarding_type: input.regarding_type.as_str(),
        regarding_id: input.regarding_id,
        owner_id: user.id,
        due_at: laravel::now(),
        done_at: laravel::now(),
    })
    .await?;
    crm::toast("success", tr("Email sent to :to.", &[("to", &input.to)]))?;

    Ok(Redirect::back())
}
