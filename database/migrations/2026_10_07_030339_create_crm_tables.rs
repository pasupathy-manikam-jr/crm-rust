use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("accounts", |table| {
            table.id();
            table.string("name").index();
            table.string("industry").nullable();
            table.string("website").nullable();
            table.string("phone").length(50).nullable();
            table.string("email").nullable().index();
            table.text("billing_address").nullable();
            table.text("shipping_address").nullable();
            // Restrict: a user who still owns records can't be deleted until they're reassigned...
            table.foreign_id("owner_id").references("users").restrict_on_delete();
            table.json("custom_fields").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("contacts", |table| {
            table.id();
            table.string("first_name");
            table.string("last_name").index();
            table.string("job_title").nullable();
            table.string("email").nullable().index();
            table.string("phone").length(50).nullable();
            table.foreign_id("account_id").nullable().constrained().null_on_delete();
            table.foreign_id("owner_id").references("users").restrict_on_delete();
            table.json("custom_fields").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("stages", |table| {
            table.id();
            table.string("name");
            table.small_integer("position").unsigned().index();
            table.tiny_integer("probability").unsigned();
            // open, won or lost: won/lost stages close the deal...
            table.string("kind").length(10).default("open");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("deals", |table| {
            table.id();
            table.string("name");
            table.foreign_id("account_id").nullable().constrained().null_on_delete();
            table.foreign_id("contact_id").nullable().constrained().null_on_delete();
            table.foreign_id("stage_id").constrained().restrict_on_delete();
            table.decimal("amount", 14, 2).default(0);
            table.tiny_integer("probability").unsigned();
            table.date("expected_close_date").nullable().index();
            table.timestamp("closed_at").nullable();
            table.foreign_id("owner_id").references("users").restrict_on_delete();
            table.json("custom_fields").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("leads", |table| {
            table.id();
            table.string("first_name");
            table.string("last_name").index();
            table.string("company").nullable();
            table.string("job_title").nullable();
            table.string("email").nullable().index();
            table.string("phone").length(50).nullable();
            table.string("source").length(30).nullable();
            table.string("status").length(30).default("new").index();
            table.timestamp("converted_at").nullable();
            table.foreign_id("converted_account_id").nullable().references("accounts").null_on_delete();
            table.foreign_id("converted_contact_id").nullable().references("contacts").null_on_delete();
            table.foreign_id("converted_deal_id").nullable().references("deals").null_on_delete();
            table.foreign_id("owner_id").references("users").restrict_on_delete();
            table.json("custom_fields").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
