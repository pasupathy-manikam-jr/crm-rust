//! Each user's saved list filters. Views are private: users only ever see or delete their own.

use std::collections::HashMap;

use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::crm;
use crate::i18n::tr;
use crate::models::{SavedView, User};

/// Query keys a view may store; anything else in the request is dropped.
const KEYS: [&str; 7] = ["search", "owner", "status", "sort", "direction", "view", "tab"];

#[laravel::input]
#[validate(authenticated)]
pub struct SavedViewForm {
    #[validate(
        required,
        one_of(
            "accounts",
            "contacts",
            "leads",
            "deals",
            "quotes",
            "cases",
            "contracts",
            "activities"
        )
    )]
    pub list: String,
    #[validate(required, max_length(60), label = "view name")]
    pub name: String,
    #[validate(each(max_length(255)))]
    pub query: Option<HashMap<String, Option<String>>>,
}

/// Saves the view, replacing one of the same name on the same list.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SavedViewForm>,
) -> laravel::Result<Redirect> {
    let filters: Map<String, Value> = input
        .query
        .unwrap_or_default()
        .into_iter()
        .filter(|(key, value)| KEYS.contains(&key.as_str()) && value.as_deref().is_some_and(|value| !value.is_empty()))
        .map(|(key, value)| (key, Value::from(value)))
        .collect();

    let existing = SavedView::query()
        .filter(SavedView::user_id.eq(user.id) & SavedView::list.eq(&input.list) & SavedView::name.eq(&input.name))
        .first()
        .await?;
    match existing {
        Some(mut view) => {
            update!(view {
                filters: Value::Object(filters)
            })
            .await?;
        }
        None => {
            create!(SavedView {
                user_id: user.id,
                list: input.list.as_str(),
                name: input.name.as_str(),
                filters: Value::Object(filters),
            })
            .await?;
        }
    }
    crm::toast("success", tr("View “:name” saved.", &[("name", &input.name)]))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let view = SavedView::query()
        .filter(SavedView::id.eq(id) & SavedView::user_id.eq(user.id))
        .first()
        .await?
        .or_abort(404)?;
    let name = view.name.clone();
    view.delete().await?;
    crm::toast("success", tr("View “:name” deleted.", &[("name", &name)]))?;

    Ok(Redirect::back())
}
