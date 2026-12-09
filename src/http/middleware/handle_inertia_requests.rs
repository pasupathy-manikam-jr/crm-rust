use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::config::crm::crm;
use crate::i18n;
use crate::models::{Activity, FieldDefinition, SavedView, SupportCase, User};

pub struct HandleInertiaRequests;

/// The user fields the PHP app sent (its `$hidden` left these), plus `two_factor_enabled` for the settings pages.
#[derive(Serialize)]
struct SharedUser<'a> {
    id: u64,
    name: &'a str,
    email: &'a str,
    locale: Option<&'a str>,
    team_id: Option<u64>,
    role: Option<&'a str>,
    email_verified_at: Option<laravel::time::Timestamp>,
    two_factor_confirmed_at: Option<laravel::time::Timestamp>,
    two_factor_enabled: bool,
    created_at: Option<laravel::time::Timestamp>,
    updated_at: Option<laravel::time::Timestamp>,
}

impl<'a> From<&'a User> for SharedUser<'a> {
    fn from(user: &'a User) -> Self {
        Self {
            id: user.id,
            name: &user.name,
            email: &user.email,
            locale: user.locale.as_deref(),
            team_id: user.team_id,
            role: user.role.as_deref(),
            email_verified_at: user.email_verified_at,
            two_factor_confirmed_at: user.two_factor_confirmed_at,
            two_factor_enabled: user.two_factor_enabled(),
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let locale = i18n::current();
        let locales: Map<String, Value> = i18n::SUPPORTED
            .iter()
            .map(|(code, label)| ((*code).to_owned(), json!(label)))
            .collect();

        let (saved_views, custom_fields, due_activities, breached_cases) = match &user {
            Some(user) => (
                json!(saved_views(user).await?),
                custom_fields().await?,
                Activity::query()
                    .filter(Activity::needs_attention() & Activity::owner_id.eq(user.id))
                    .count()
                    .await?,
                breached_cases(user).await?,
            ),
            None => (json!([]), json!([]), 0, 0),
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            locale => &locale,
            locales => locales,
            // Sent once per language (and file version) and remembered by the browser.
            translations => inertia::once({
                let locale = locale.clone();
                move || async move { i18n::translations(&locale) }
            }).once_as(i18n::version(&locale)),
            currency => crm().currency,
            savedViews => saved_views,
            customFields => custom_fields,
            auth => json!({
                "user": user.as_ref().map(SharedUser::from),
                "can": {
                    "manageUsers": user.as_ref().is_some_and(User::can_manage_users),
                    "manageCatalog": user.as_ref().is_some_and(User::can_manage_catalog),
                },
                "dueActivities": due_activities,
                "breachedCases": breached_cases,
            }),
            sidebarOpen => request.cookie("sidebar_state").is_none_or(|state| state == "true"),
        })
    }
}

async fn saved_views(user: &User) -> laravel::Result<Vec<SavedView>> {
    SavedView::query()
        .filter(SavedView::user_id.eq(user.id))
        .order_by(SavedView::name.asc())
        .get()
        .await
}

/// Active custom fields grouped by record type, as the PHP `groupBy('entity')` (an empty list when none).
async fn custom_fields() -> laravel::Result<Value> {
    let fields = FieldDefinition::query()
        .filter(FieldDefinition::active.eq(true))
        .order_by(FieldDefinition::position.asc())
        .order_by(FieldDefinition::id.asc())
        .get()
        .await?;
    if fields.is_empty() {
        return Ok(json!([]));
    }
    let mut grouped = Map::new();
    for field in fields {
        let entry = json!({
            "entity": field.entity, "key": field.key, "label": field.label,
            "type": field.kind, "options": field.options, "required": field.required,
        });
        if let Some(list) = grouped
            .entry(field.entity.clone())
            .or_insert_with(|| json!([]))
            .as_array_mut()
        {
            list.push(entry);
        }
    }
    Ok(Value::Object(grouped))
}

async fn breached_cases(user: &User) -> laravel::Result<u64> {
    SupportCase::query()
        .filter(SupportCase::breached())
        .when_some(user.visible_owner_ids().await?, |query, ids| {
            query.filter(SupportCase::owner_id.is_in(ids))
        })
        .count()
        .await
}
