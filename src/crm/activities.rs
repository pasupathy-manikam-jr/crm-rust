use std::collections::HashMap;

use serde_json::{Value, json};

use super::RecordType;
use crate::models::Activity;

/// PHP `ActivityController::present`: the activity with its owner and the record it is about.
/// The activities must have `owner` loaded.
pub async fn present(activities: Vec<Activity>) -> laravel::Result<Vec<Value>> {
    let mut ids: HashMap<RecordType, Vec<u64>> = HashMap::new();
    for activity in &activities {
        if let (Some(kind), Some(id)) = (
            activity.regarding_type.as_deref().and_then(RecordType::parse),
            activity.regarding_id,
        ) {
            ids.entry(kind).or_default().push(id);
        }
    }
    let mut names: HashMap<(RecordType, u64), String> = HashMap::new();
    for (kind, ids) in ids {
        names.extend(kind.names(&ids).await?.into_iter().map(|(id, name)| ((kind, id), name)));
    }

    Ok(activities
        .into_iter()
        .map(|activity| {
            let regarding = activity
                .regarding_type
                .as_deref()
                .and_then(RecordType::parse)
                .zip(activity.regarding_id)
                .and_then(|(kind, id)| {
                    names
                        .get(&(kind, id))
                        .map(|name| json!({ "type": kind.alias(), "id": id, "name": name }))
                });
            json!({
                "id": activity.id,
                "type": activity.kind,
                "subject": activity.subject,
                "notes": activity.notes,
                "due_at": activity.due_at,
                "done_at": activity.done_at,
                "owner_id": activity.owner_id,
                "regarding_type": activity.regarding_type,
                "regarding_id": activity.regarding_id,
                "owner": activity.owner.try_loaded().map(|owner| json!({ "id": owner.id, "name": owner.name })),
                "regarding": regarding,
            })
        })
        .collect())
}
