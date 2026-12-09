//! What every record page's tabs show (PHP `ListsRecords::recordTabProps`): activities (open first, soonest due),
//! notes and files (newest first) and its change history.

use laravel::db;
use laravel::inertia::{Props, props};
use serde_json::{Value, json};

use super::options::{ACTIVITY_TYPES, choices, person};
use super::{RecordType, activities, history};
use crate::models::{Activity, Attachment, Note};

pub async fn props(kind: RecordType, id: u64) -> laravel::Result<Props> {
    let activities = Activity::query()
        .with(Activity::owner)
        .filter(Activity::not_deleted() & Activity::regarding_type.eq(kind.alias()) & Activity::regarding_id.eq(id))
        .order_by(db::raw!("done_at is not null"))
        .order_by(db::raw!("due_at is null"))
        .order_by(Activity::due_at)
        .order_by(Activity::done_at.desc())
        .get()
        .await?;

    let notes: Vec<Value> = Note::query()
        .with(Note::author)
        .filter(Note::notable_type.eq(kind.alias()) & Note::notable_id.eq(id))
        .order_by(Note::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|note| {
            json!({
                "id": note.id, "body": note.body, "user_id": note.user_id, "created_at": note.created_at,
                "author": person(note.author.try_loaded().and_then(Option::as_ref)),
            })
        })
        .collect();

    let attachments: Vec<Value> = Attachment::query()
        .with(Attachment::uploader)
        .filter(Attachment::attachable_type.eq(kind.alias()) & Attachment::attachable_id.eq(id))
        .order_by(Attachment::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|file| {
            json!({
                "id": file.id, "name": file.name, "mime_type": file.mime_type, "size": file.size,
                "user_id": file.user_id, "created_at": file.created_at,
                "uploader": person(file.uploader.try_loaded().and_then(Option::as_ref)),
            })
        })
        .collect();

    Ok(props! {
        activities => activities::present(activities).await?,
        activityTypes => choices(&ACTIVITY_TYPES),
        notes => notes,
        attachments => attachments,
        history => history::for_record(kind, id).await?,
    })
}
