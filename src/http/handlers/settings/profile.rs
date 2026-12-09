//! PHP `Settings\ProfileController`: name and email. There is no self-service account deletion.
use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::json;

use crate::i18n;
use crate::models::User;

pub async fn edit(session: Session) -> Page {
    inertia::render(
        "settings/profile",
        props! {
            mustVerifyEmail => false,
            status => session.get::<String>("status"),
        },
    )
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let email_verified_at = user.email_verified_at.filter(|_| form.email == user.email);
    update!(user {
        name: form.name,
        email: form.email,
        email_verified_at: email_verified_at
    })
    .await?;
    inertia::flash(
        "toast",
        json!({ "type": "success", "message": i18n::t("Profile updated.") }),
    )?;
    Ok(Redirect::route(edit, ()))
}
