use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("support_cases", |table| {
            table.id();
            table.string("number").length(20).unique();
            table.string("subject");
            table.text("description").nullable();
            table.foreign_id("account_id").nullable().constrained().null_on_delete();
            table.foreign_id("contact_id").nullable().constrained().null_on_delete();
            table.string("priority").length(20).default("normal");
            table.string("status").length(20).default("open").index();
            table.timestamp("sla_due_at").index();
            table.timestamp("resolved_at").nullable();
            // Set when the breach notice goes out, so it goes out once...
            table.timestamp("escalated_at").nullable();
            table.foreign_id("owner_id").references("users").restrict_on_delete();
            table.json("custom_fields").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("contracts", |table| {
            table.id();
            table.string("name");
            table.foreign_id("account_id").constrained().restrict_on_delete();
            table.foreign_id("contact_id").nullable().constrained().null_on_delete();
            table.foreign_id("quote_id").nullable().constrained().null_on_delete();
            table.string("status").length(20).default("draft").index();
            table.date("start_date");
            table.date("end_date").index();
            table.decimal("value", 14, 2).default(0);
            table.text("renewal_terms").nullable();
            table.small_integer("notice_days").unsigned().default(30);
            table.timestamp("reminded_at").nullable();
            table.foreign_id("renewal_deal_id").nullable().references("deals").null_on_delete();
            table.foreign_id("owner_id").references("users").restrict_on_delete();
            table.json("custom_fields").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
