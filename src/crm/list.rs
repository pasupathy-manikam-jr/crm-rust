//! The search, owner filter, sorting and paging every CRM list page shares (PHP `ListsRecords::listRecords`).

use std::collections::HashMap;

use laravel::db::{self, Builder, Condition, col};
use laravel::model::Model;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde_json::{Map, Value, json};

use super::{RecordType, custom_fields};
use crate::models::{FieldDefinition, User};

const PER_PAGE: u64 = 25;

/// The list page's query string, read as PHP's `$request->query(..)`: any key, blank when absent. Custom-field
/// filters are `cf_<key>`, so the keys aren't known up front.
pub struct ListQuery(HashMap<String, String>);

impl ListQuery {
    pub fn from_request(request: &Request) -> Self {
        let pairs: Vec<(String, String)> =
            serde_urlencoded::from_str(request.uri().query().unwrap_or_default()).unwrap_or_default();
        Self(pairs.into_iter().collect())
    }

    pub fn get(&self, key: &str) -> &str {
        self.0.get(key).map_or("", |value| value.trim())
    }

    /// The query with `key` set when the request didn't send it.
    pub fn with_default(mut self, key: &str, value: impl Into<String>) -> Self {
        self.0.entry(key.to_owned()).or_insert_with(|| value.into());
        self
    }

    /// `?new=1&account=ID&contact=ID` (from an account or contact page) opens the add form with those filled in; the
    /// form still checks the user can see them. Null without `new`.
    pub fn record_defaults(&self) -> Value {
        if !matches!(self.get("new"), "1" | "true" | "on" | "yes") {
            return Value::Null;
        }
        let id = |key| self.get(key).parse::<u64>().ok().filter(|id| *id > 0);
        json!({ "account_id": id("account"), "contact_id": id("contact") })
    }

    /// The owner filter: one person's id, `everyone`, or blank.
    pub fn owner_id(&self) -> Option<u64> {
        let owner = self.get("owner");
        owner
            .bytes()
            .all(|byte| byte.is_ascii_digit())
            .then(|| owner.parse().ok())
            .flatten()
    }
}

/// Only live records within the user's visibility (PHP's `Owned` scope and soft deletes).
pub async fn visible<M: Model>(query: Builder<M>, user: &User) -> laravel::Result<Builder<M>> {
    Ok(query
        .filter(col("deleted_at").is_null())
        .when_some(user.visible_owner_ids().await?, |query, ids| {
            query.filter(col("owner_id").is_in(ids))
        }))
}

/// How one list searches and sorts.
pub struct Listing {
    /// The record type whose custom fields filter and sort the list; activities have none.
    pub kind: Option<RecordType>,
    /// Columns the search box matches.
    pub searchable: &'static [&'static str],
    /// Columns a header click may sort by; anything else falls back to the default.
    pub sortable: &'static [&'static str],
    pub default_sort: &'static str,
    pub default_direction: &'static str,
}

impl Listing {
    async fn custom_fields(&self) -> laravel::Result<Vec<FieldDefinition>> {
        match self.kind {
            Some(kind) => custom_fields::active_for(kind).await,
            None => Ok(Vec::new()),
        }
    }

    /// The search box, owner filter and `cf_<key>` filters on dropdown and yes/no custom fields (only active
    /// fields' keys are read, so the JSON path never comes from the request).
    pub async fn filter<M: Model>(&self, query: &ListQuery, builder: Builder<M>) -> laravel::Result<Builder<M>> {
        let search = query.get("search");
        let mut builder = builder
            .when(!search.is_empty(), |builder| {
                builder.filter(db::any(
                    self.searchable.iter().map(|column| col(column).contains(search)),
                ))
            })
            .when_some(query.owner_id(), |builder, owner| {
                builder.filter(col("owner_id").eq(owner))
            });

        for field in self.custom_fields().await? {
            let value = query.get(&format!("cf_{}", field.key));
            if value.is_empty() {
                continue;
            }
            let path = format!("custom_fields->{}", field.key);
            let condition: Option<Condition> = match field.kind.as_str() {
                "select" => Some(col(path).eq(value.to_owned())),
                "checkbox" => Some(col(path).eq(value == "1")),
                _ => None,
            };
            builder = builder.filter(condition);
        }
        Ok(builder)
    }

    /// One page of 25 with the query string kept on page links, and the `filters` prop the page shows.
    pub async fn paginate<M: Model>(
        &self,
        query: &ListQuery,
        builder: Builder<M>,
    ) -> laravel::Result<(Paginator<M>, Map<String, Value>)> {
        let custom = self.custom_fields().await?;
        let requested = query.get("sort");
        let custom_sort = requested
            .strip_prefix("custom:")
            .and_then(|key| custom.iter().find(|field| field.key == key));
        let sort = if self.sortable.contains(&requested) || custom_sort.is_some() {
            requested
        } else {
            self.default_sort
        };
        let direction = match query.get("direction") {
            direction @ ("asc" | "desc") => direction,
            _ => self.default_direction,
        };
        let descending = direction == "desc";

        let order = match custom_sort {
            // Numbers sort as numbers; text, dates (Y-m-d) and choices as text.
            Some(field) => {
                let path = format!("$.\"{}\"", field.key);
                if field.kind == "number" {
                    db::raw!("cast(json_unquote(json_extract(custom_fields, {path})) as decimal(20,4))")
                } else {
                    db::raw!("json_unquote(json_extract(custom_fields, {path}))")
                }
            }
            None => db::raw!(db::AssertSqlSafe(format!("`{sort}`"))),
        };
        let order = if descending { order.desc() } else { order.asc() };

        let records = self
            .filter(query, builder)
            .await?
            .order_by(order)
            .order_by(col("id"))
            .paginate(PER_PAGE)
            .await?
            .with_query_string();

        let mut filters = Map::new();
        for key in ["search", "owner"] {
            filters.insert(key.to_owned(), json!(query.get(key)));
        }
        filters.insert("sort".to_owned(), json!(sort));
        filters.insert("direction".to_owned(), json!(direction));
        for field in &custom {
            let key = format!("cf_{}", field.key);
            let value = query.get(&key);
            if !value.is_empty() {
                filters.insert(key, json!(value));
            }
        }
        Ok((records, filters))
    }
}
