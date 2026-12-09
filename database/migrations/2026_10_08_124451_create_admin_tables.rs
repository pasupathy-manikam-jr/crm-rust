use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("field_definitions", |table| {
            table.id();
            table.string("entity").length(20);
            // Key inside the record's custom_fields JSON; fixed once created...
            table.string("key").length(64);
            table.string("label");
            table.string("type").length(20);
            table.json("options").nullable();
            table.boolean("required").default(false);
            table.small_integer("position").unsigned().default(0);
            table.boolean("active").default(true);
            table.timestamps();
            table.unique(["entity", "key"]);
        })
        .await?;

    tx.schema()
        .create("saved_views", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("list").length(20);
            table.string("name").length(60);
            table.json("query");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("web_forms", |table| {
            table.id();
            table.string("name");
            table.string("token").length(40).unique();
            table.foreign_id("owner_id").references("users").restrict_on_delete();
            table.string("redirect_url").nullable();
            table.boolean("active").default(true);
            table.integer("submissions").unsigned().default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("workflow_rules", |table| {
            table.id();
            table.string("name");
            table.string("module").length(20);
            // created, updated, or saved (either)...
            table.string("event").length(20);
            table.json("conditions");
            table.json("actions");
            table.boolean("active").default(true);
            table.integer("runs_count").unsigned().default(0);
            table.timestamps();
            table.index(["module", "active"]);
        })
        .await?;

    tx.schema()
        .create("holidays", |table| {
            table.id();
            table.date("date").unique();
            table.string("name");
            table.timestamps();
        })
        .await
}
