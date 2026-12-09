use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Rules, ValidatesRequest};

use crate::crm::{self, RecordType, rules};
use crate::i18n::t;
use crate::models::{Note, User};

#[laravel::input(fills = Note)]
pub struct NoteForm {
    #[validate(required)]
    pub notable_type: String,
    #[validate(required)]
    pub notable_id: u64,
    #[validate(required, max_length(10000), label = "note")]
    pub body: String,
}

impl ValidatesRequest for NoteForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user = rules::user(request).await?;
        Ok(rules::reference(rules, "notable_type", "notable_id", &user))
    }
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NoteForm>,
) -> laravel::Result<Redirect> {
    create!(Note {
        user_id: user.id,
        ..input
    })
    .await?;
    crm::toast("success", t("Note added."))?;

    Ok(Redirect::back())
}

/// Authors delete their own notes, admins any; the record must still be visible.
pub async fn destroy(Authenticated(user): Authenticated<User>, note: Note) -> laravel::Result<Redirect> {
    let visible = match RecordType::parse(&note.notable_type) {
        Some(kind) => kind.is_visible_to(note.notable_id, &user).await?,
        None => false,
    };
    laravel::abort_unless(visible, 404)?;
    laravel::abort_unless(note.user_id == Some(user.id) || user.can_manage_users(), 403)?;

    note.delete().await?;
    crm::toast("success", t("Note deleted."))?;

    Ok(Redirect::back())
}
