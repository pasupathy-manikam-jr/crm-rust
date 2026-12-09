//! Merging a group of duplicates into the record to keep.

use std::collections::HashMap;

use laravel::prelude::*;
use laravel::validation::invalid;

use crate::crm::{self, ListType, RecordType, merge};
use crate::http::handlers::{accounts, contacts, leads};
use crate::i18n::tr;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct MergeForm {
    #[validate(required)]
    pub survivor_id: u64,
    #[validate(required, min_items(2), max_items(20))]
    pub ids: Vec<u64>,
    pub values: Option<HashMap<String, u64>>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(list): Params<ListType>,
    Valid(input): Valid<MergeForm>,
) -> laravel::Result<Redirect> {
    let kind = list.kind();
    let survivor = match merge::run(
        kind,
        input.survivor_id,
        &input.ids,
        &input.values.unwrap_or_default(),
        &user,
    )
    .await?
    {
        Ok(survivor) => survivor,
        Err(message) => invalid!(merge => message),
    };
    let count = input.ids.len().to_string();
    crm::toast("success", tr(":count records merged.", &[("count", &count)]))?;

    Ok(match kind {
        RecordType::Account => redirect!(accounts::show, survivor),
        RecordType::Contact => redirect!(contacts::show, survivor),
        _ => redirect!(leads::show, survivor),
    })
}
