//! Records that are probably the same company or person (PHP `Duplicates`): same email, same phone (digits only,
//! 7+), or the same normalised name, among what the current user can see.

use std::collections::HashMap;

use laravel::db::{self, Builder, col};
use laravel::model::Model;
use serde::Serialize;
use serde_json::{Value, json};

use super::RecordType;
use super::list::visible;
use super::options::brief;
use crate::i18n::tr;
use crate::models::{Account, Contact, Lead, User};

/// Fields a merge can take from any of the records.
pub fn mergeable(kind: RecordType) -> &'static [&'static str] {
    match kind {
        RecordType::Account => &[
            "name",
            "industry",
            "website",
            "phone",
            "email",
            "billing_address",
            "shipping_address",
        ],
        RecordType::Contact => &["first_name", "last_name", "job_title", "email", "phone", "account_id"],
        _ => &[
            "first_name",
            "last_name",
            "company",
            "job_title",
            "email",
            "phone",
            "source",
            "status",
        ],
    }
}

/// Groups of two or more visible records that share any match key, each in id order, with `owner` as `{id, name}`.
// ponytail: compares every visible record in Rust; fine to tens of thousands, move to indexed normalised columns past that.
pub async fn groups(kind: RecordType, user: &User) -> laravel::Result<Vec<Vec<Value>>> {
    let records = records(kind, user, None).await?;
    let mut parent: Vec<usize> = (0..records.len()).collect();
    let mut first_with: HashMap<String, usize> = HashMap::new();
    for (index, record) in records.iter().enumerate() {
        for key in keys(kind, record) {
            match first_with.get(&key) {
                Some(&other) => {
                    let (root, other_root) = (find(&mut parent, index), find(&mut parent, other));
                    parent[root] = other_root;
                }
                None => {
                    first_with.insert(key, index);
                }
            }
        }
    }

    let mut order: Vec<usize> = Vec::new();
    let mut members: HashMap<usize, Vec<Value>> = HashMap::new();
    for (index, record) in records.into_iter().enumerate() {
        let root = find(&mut parent, index);
        if !members.contains_key(&root) {
            order.push(root);
        }
        members.entry(root).or_default().push(record);
    }
    let owners = owner_names(order.iter().flat_map(|root| &members[root])).await?;
    Ok(order
        .into_iter()
        .filter_map(|root| members.remove(&root))
        .filter(|group| group.len() > 1)
        .map(|group| {
            group
                .into_iter()
                .map(|mut record| {
                    let owner = record["owner_id"].as_u64().unwrap_or_default();
                    record["owner"] = owners.get(&owner).map_or(Value::Null, |name| brief(owner, name));
                    record
                })
                .collect()
        })
        .collect())
}

/// Visible live records of the type as JSON, in id order; only `ids` when given.
pub async fn records(kind: RecordType, user: &User, ids: Option<&[u64]>) -> laravel::Result<Vec<Value>> {
    match kind {
        RecordType::Account => load(Account::query(), user, ids).await,
        RecordType::Contact => load(Contact::query(), user, ids).await,
        _ => load(Lead::query(), user, ids).await,
    }
}

async fn load<M: Model + Serialize>(
    query: Builder<M>,
    user: &User,
    ids: Option<&[u64]>,
) -> laravel::Result<Vec<Value>> {
    let rows = visible(query, user)
        .await?
        .when_some(ids, |query, ids| query.filter(col("id").is_in(ids)))
        .order_by(col("id"))
        .get()
        .await?;
    Ok(rows.iter().map(|row| json!(row)).collect())
}

async fn owner_names(records: impl Iterator<Item = &Value>) -> laravel::Result<HashMap<u64, String>> {
    let ids: Vec<u64> = records.filter_map(|record| record["owner_id"].as_u64()).collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(User::query()
        .filter(User::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|user| (user.id, user.name))
        .collect())
}

fn find(parent: &mut [usize], index: usize) -> usize {
    let mut root = index;
    while parent[root] != root {
        root = parent[root];
    }
    parent[index] = root;
    root
}

/// Match keys for a record: `e:<email>`, `p:<last 9 digits>`, `n:<normalised name>`.
pub fn keys(kind: RecordType, record: &Value) -> Vec<String> {
    let text = |field: &str| record.get(field).and_then(Value::as_str).unwrap_or_default().to_owned();
    let email = text("email").trim().to_lowercase();
    let phone: String = text("phone").chars().filter(char::is_ascii_digit).collect();
    let name = match kind {
        RecordType::Account => company_name(&text("name")),
        _ => squash(&format!("{} {}", text("first_name"), text("last_name"))),
    };

    let mut keys = Vec::new();
    if !email.is_empty() {
        keys.push(format!("e:{email}"));
    }
    if phone.len() >= 7 {
        keys.push(format!("p:{}", &phone[phone.len().saturating_sub(9)..]));
    }
    if name.chars().count() >= 3 {
        keys.push(format!("n:{name}"));
    }
    keys
}

/// The name of the first other visible record that looks like this one.
// ponytail: compares every visible record in Rust; fine to tens of thousands, move to indexed normalised columns past that.
pub async fn first_match(kind: RecordType, record: &Value, user: &User) -> laravel::Result<Option<String>> {
    let wanted = keys(kind, record);
    if wanted.is_empty() {
        return Ok(None);
    }
    let id = record.get("id").and_then(Value::as_u64).unwrap_or_default();
    let others = db::table(kind.table())
        .filter(col("id").ne(id) & col("deleted_at").is_null())
        .when_some(user.visible_owner_ids().await?, |query, ids| {
            query.filter(col("owner_id").is_in(ids))
        });
    let others: Vec<Value> = match kind {
        RecordType::Account => others
            .select(["name", "email", "phone"])
            .get::<(String, Option<String>, Option<String>)>()
            .await?
            .into_iter()
            .map(|(name, email, phone)| json!({ "name": name, "email": email, "phone": phone }))
            .collect(),
        _ => others
            .select(["first_name", "last_name", "full_name", "email", "phone"])
            .get::<(String, String, String, Option<String>, Option<String>)>()
            .await?
            .into_iter()
            .map(|(first_name, last_name, full_name, email, phone)| {
                json!({ "first_name": first_name, "last_name": last_name, "full_name": full_name, "email": email, "phone": phone })
            })
            .collect(),
    };
    Ok(others
        .into_iter()
        .find(|other| keys(kind, other).iter().any(|key| wanted.contains(key)))
        .and_then(|other| other.get(kind.name_column()).and_then(Value::as_str).map(str::to_owned)))
}

/// The "added" toast after a create, or a warning naming what it looks like (Find duplicates can merge them).
pub async fn flash_created(kind: RecordType, record: &Value, name: &str, user: &User) -> laravel::Result<()> {
    match first_match(kind, record, user).await? {
        None => super::toast("success", tr(":name added.", &[("name", name)])),
        Some(other) => super::toast(
            "warning",
            tr(
                ":name added. It looks like “:match” already in your list; use Find duplicates to merge.",
                &[("name", name), ("match", &other)],
            ),
        ),
    }
}

fn company_name(name: &str) -> String {
    const SUFFIXES: [&str; 12] = [
        "sdn bhd",
        "bhd",
        "inc",
        "ltd",
        "llc",
        "plc",
        "co",
        "company",
        "corp",
        "corporation",
        "group",
        "limited",
    ];
    let words: Vec<String> = name
        .to_lowercase()
        .replace("sdn. bhd", "sdn bhd")
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect();
    let joined = format!(" {} ", words.join(" "));
    let stripped = SUFFIXES
        .iter()
        .fold(joined, |text, suffix| text.replace(&format!(" {suffix} "), " "));
    squash(&stripped)
}

fn squash(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn companies_match_without_their_legal_suffix() {
        let a = keys(RecordType::Account, &json!({ "name": "Teraju Logistics Sdn Bhd" }));
        let b = keys(RecordType::Account, &json!({ "name": "Teraju Logistics" }));
        assert_eq!(a, b);
    }

    #[test]
    fn people_match_on_email_and_phone_digits() {
        let keys = keys(
            RecordType::Contact,
            &json!({ "first_name": "Aina", "last_name": "Z", "email": " Aina@X.my ", "phone": "+60 12-345 6789" }),
        );
        assert_eq!(keys, ["e:aina@x.my", "p:123456789", "n:ainaz"]);
    }
}
