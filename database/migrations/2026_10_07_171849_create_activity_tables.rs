use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("activities", |table| {
            table.id();
            table.string("type").length(20);
            table.string("subject");
            table.text("notes").nullable();
            table.timestamp("due_at").nullable().index();
            table.timestamp("done_at").nullable().index();
            // The account, contact, lead, deal, case or contract it's about, if any...
            table.nullable_morphs("regarding");
            // The assignee...
            table.foreign_id("owner_id").references("users").restrict_on_delete();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("notes", |table| {
            table.id();
            table.morphs("notable");
            table.text("body");
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("attachments", |table| {
            table.id();
            table.morphs("attachable");
            table.string("name");
            // Path under storage/app/private; files are only served through the attachments handler...
            table.string("path");
            table.string("mime_type").length(120).nullable();
            table.big_integer("size").unsigned();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            table.morphs("auditable");
            table.string("event").length(20);
            // {"field": [old, new]}...
            table.json("changes").nullable();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.timestamp("created_at").nullable().index();
        })
        .await
}
