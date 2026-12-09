//! Ticking an activity marks it done; ticking it again reopens it.

use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::crm;
use crate::i18n::tr;
use crate::models::{Activity, User};

pub async fn update(Authenticated(user): Authenticated<User>, mut activity: Activity) -> laravel::Result<Redirect> {
    crm::ensure_visible(&user, activity.owner_id, activity.deleted_at).await?;
    let done_at: Option<Timestamp> = match activity.done_at {
        Some(_) => None,
        None => Some(laravel::now().timestamp()),
    };
    update!(activity { done_at }).await?;

    let subject = [("subject", activity.subject.as_str())];
    let message = if activity.done_at.is_some() {
        tr("Done: :subject.", &subject)
    } else {
        tr("Reopened: :subject.", &subject)
    };
    crm::toast("success", message)?;

    Ok(Redirect::back())
}
