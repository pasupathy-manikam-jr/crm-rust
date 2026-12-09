//! PHP `Api\V1\RecordController` (REST API v1): leads, contacts, accounts, deals, cases and contracts over
//! `/api/v1/<type>`, with Sanctum personal access tokens (`http::guards`). The token's user is the signed-in user, so
//! their visibility applies (others' records are 404) and writes go through the app's own record forms.

use laravel::db::{Builder, col};
use laravel::http::{Next, Response, middleware};
use laravel::model::Model;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::clock;
use crate::crm::RecordType;
use crate::models::{Account, Contact, Contract, Deal, Lead, SupportCase, User};

/// `GET /api/v1/me`.
pub async fn me(Authenticated(user): Authenticated<User>) -> Json<Value> {
    Json(json!({ "id": user.id, "name": user.name, "email": user.email }))
}

/// List filters: search, updated_since (for syncing), owner_id, status (where the type has one), stage_id (deals),
/// per_page (max 100). Values that don't fit are ignored.
#[laravel::query]
pub struct Filters {
    #[validate(max_length(255))]
    pub search: Option<String>,
    pub updated_since: Option<String>,
    pub owner_id: Option<u64>,
    #[validate(max_length(30))]
    pub status: Option<String>,
    pub stage_id: Option<u64>,
    #[validate(min_value(1), max_value(100))]
    pub per_page: Option<u64>,
}

/// A page of records, oldest first, as a Laravel resource collection (`data`, `links`, `meta`).
async fn index<M: Model + serde::Serialize>(
    kind: RecordType,
    builder: Builder<M>,
    filters: &Filters,
    searchable: &[&str],
) -> laravel::Result<Json<Value>> {
    let search = filters.search.as_deref().filter(|search| !search.is_empty());
    let matches_search = search.and_then(|search| {
        searchable
            .iter()
            .map(|column| col(*column).contains(search))
            .reduce(|matches, column| matches | column)
    });
    let since = filters.updated_since.as_deref().and_then(clock::parse_local);
    let status = filters
        .status
        .as_deref()
        .filter(|_| matches!(kind, RecordType::Lead | RecordType::Case | RecordType::Contract));
    let stage = filters.stage_id.filter(|_| kind == RecordType::Deal);

    let page: Paginator<M> = builder
        .when_some(matches_search, |builder, matches| builder.filter(matches))
        .when_some(since, |builder, since| builder.filter(col("updated_at").ge(since)))
        .when_some(filters.owner_id, |builder, owner| {
            builder.filter(col("owner_id").eq(owner))
        })
        .when_some(status, |builder, status| builder.filter(col("status").eq(status)))
        .when_some(stage, |builder, stage| builder.filter(col("stage_id").eq(stage)))
        .order_by(col("id"))
        .paginate(filters.per_page.unwrap_or(25))
        .await?
        .with_query_string();

    let data = page
        .items()
        .iter()
        .map(|record| kind.resource(record))
        .collect::<laravel::Result<Vec<Value>>>()?;
    let paginator = json!(page);
    let meta: Map<String, Value> = [
        "current_page",
        "from",
        "last_page",
        "links",
        "path",
        "per_page",
        "to",
        "total",
    ]
    .into_iter()
    .map(|key| (key.to_owned(), paginator[key].clone()))
    .collect();

    Ok(Json(json!({
        "data": data,
        "links": {
            "first": paginator["first_page_url"],
            "last": paginator["last_page_url"],
            "prev": paginator["prev_page_url"],
            "next": paginator["next_page_url"],
        },
        "meta": meta,
    })))
}

fn one(kind: RecordType, record: &impl serde::Serialize) -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "data": kind.resource(record)? })))
}

/// On create, the owner defaults to the token's user.
#[middleware]
pub async fn default_owner(mut request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    if let Some(user) = user {
        request.transform_input(move |input| {
            if input.get("owner_id").is_none_or(Value::is_null) {
                input.insert("owner_id".to_owned(), json!(user.id));
            }
        });
    }
    Ok(next.run(request).await)
}

/// PUT or PATCH: fields left out keep their values (custom fields merge key by key in the handler).
#[middleware]
pub async fn keep_unsent(mut request: Request, next: Next) -> laravel::Result<Response> {
    let current = RecordType::ALL.into_iter().find_map(|kind| {
        let id = request.route(kind.alias())?.parse::<u64>().ok()?;
        Some((kind, id))
    });
    if let Some((kind, id)) = current
        && let Some(Value::Object(mut current)) = current_values(kind, id).await?
    {
        for key in [
            "id",
            "custom_fields",
            "created_at",
            "updated_at",
            "deleted_at",
            "full_name",
        ] {
            current.remove(key);
        }
        request.transform_input(move |input| {
            for (key, value) in &current {
                if !input.contains_key(key) {
                    input.insert(key.clone(), value.clone());
                }
            }
        });
    }
    Ok(next.run(request).await)
}

async fn current_values(kind: RecordType, id: u64) -> laravel::Result<Option<Value>> {
    Ok(match kind {
        RecordType::Account => Account::find(id).await?.map(|record| json!(record)),
        RecordType::Contact => Contact::find(id).await?.map(|record| json!(record)),
        RecordType::Lead => Lead::find(id).await?.map(|record| json!(record)),
        RecordType::Deal => Deal::find(id).await?.map(|record| json!(record)),
        RecordType::Case => SupportCase::find(id).await?.map(|record| json!(record)),
        RecordType::Contract => Contract::find(id).await?.map(|record| json!(record)),
    })
}

/// One record type's endpoints, writing through the app's record form (`$form`) as its handlers do.
macro_rules! records {
    ($module:ident, $model:ident, $form:path, $kind:expr, [$($column:literal),+]) => {
        pub mod $module {
            use laravel::model::{create, update};
            use laravel::prelude::*;
            use serde_json::{Value, json};

            use crate::crm::list::visible;
            use crate::crm::{self, RecordType, audit, custom_fields};
            use crate::models::{$model, User};

            use super::Filters;

            const KIND: RecordType = $kind;

            pub async fn index(
                Authenticated(user): Authenticated<User>,
                Query(filters): Query<Filters>,
            ) -> laravel::Result<Json<Value>> {
                let builder = visible($model::query(), &user).await?;
                super::index(KIND, builder, &filters, &[$($column),+]).await
            }

            pub async fn show(
                Authenticated(user): Authenticated<User>,
                Params(id): Params<u64>,
            ) -> laravel::Result<Json<Value>> {
                let record = find(&user, id).await?;
                super::one(KIND, &record)
            }

            pub async fn store(
                Authenticated(user): Authenticated<User>,
                Valid(input): Valid<$form>,
            ) -> laravel::Result<Response> {
                let custom = custom_fields::merge(KIND, None, input.custom_fields.as_ref()).await?;
                let record = create!($model {
                    custom_fields: custom,
                    ..&input
                })
                .await?;
                audit::created(KIND, &record, Some(user.id)).await?;
                let record = $model::find_or_fail(record.id).await?;
                Ok((StatusCode::CREATED, super::one(KIND, &record)?).into_response())
            }

            pub async fn update(
                Authenticated(user): Authenticated<User>,
                Params(id): Params<u64>,
                Valid(input): Valid<$form>,
            ) -> laravel::Result<Json<Value>> {
                let mut record = find(&user, id).await?;
                let before = json!(record);
                let custom =
                    custom_fields::merge(KIND, record.custom_fields.as_ref(), input.custom_fields.as_ref()).await?;
                update!(record {
                    custom_fields: custom,
                    ..&input
                })
                .await?;
                audit::updated(KIND, &before, &record, Some(user.id)).await?;
                super::one(KIND, &$model::find_or_fail(id).await?)
            }

            pub async fn destroy(
                Authenticated(user): Authenticated<User>,
                Params(id): Params<u64>,
            ) -> laravel::Result<StatusCode> {
                let mut record = find(&user, id).await?;
                update!(record {
                    deleted_at: laravel::now()
                })
                .await?;
                audit::deleted(KIND, record.id, Some(user.id)).await?;
                Ok(StatusCode::NO_CONTENT)
            }

            async fn find(user: &User, id: u64) -> laravel::Result<$model> {
                let record = $model::find_or_fail(id).await?;
                crm::ensure_visible(user, record.owner_id, record.deleted_at).await?;
                Ok(record)
            }
        }
    };
}

records!(
    leads,
    Lead,
    crate::http::handlers::leads::LeadForm,
    RecordType::Lead,
    ["first_name", "last_name", "company", "email", "phone"]
);
records!(
    contacts,
    Contact,
    crate::http::handlers::contacts::ContactForm,
    RecordType::Contact,
    ["first_name", "last_name", "email", "phone"]
);
records!(
    accounts,
    Account,
    crate::http::handlers::accounts::AccountForm,
    RecordType::Account,
    ["name", "email", "phone"]
);
records!(
    deals,
    Deal,
    crate::http::handlers::deals::DealForm,
    RecordType::Deal,
    ["name"]
);
records!(
    cases,
    SupportCase,
    crate::http::handlers::cases::CaseForm,
    RecordType::Case,
    ["number", "subject"]
);
records!(
    contracts,
    Contract,
    crate::http::handlers::contracts::ContractForm,
    RecordType::Contract,
    ["name"]
);
