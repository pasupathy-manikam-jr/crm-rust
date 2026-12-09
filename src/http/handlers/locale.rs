use laravel::auth::Auth;
use laravel::cookie::Cookie;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::ToSpan;

use crate::i18n;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ChangeLocale {
    #[validate(required)]
    locale: String,
}

/// The language switch, for guests (sign-in page) and signed-in users alike.
pub async fn update(auth: Auth<User>, Valid(input): Valid<ChangeLocale>) -> laravel::Result<Redirect> {
    if !i18n::is_supported(&input.locale) {
        laravel::validation::invalid!(locale => i18n::t("The selected locale is invalid."));
    }
    if let Some(mut user) = auth.user().await? {
        update!(user {
            locale: Some(input.locale.clone())
        })
        .await?;
    }

    // Not encrypted (see app.rs) and readable by the page script.
    Ok(Redirect::back().with_cookie(
        Cookie::new("locale", input.locale)
            .max_age((5 * 365).days())
            .http_only(false),
    ))
}
