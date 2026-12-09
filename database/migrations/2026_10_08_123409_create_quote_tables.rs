use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name");
            table.string("sku").length(64).nullable().unique();
            table.text("description").nullable();
            table.decimal("unit_price", 14, 2).default(0);
            table.decimal("tax_rate", 5, 2).default(0);
            table.boolean("active").default(true).index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("quotes", |table| {
            table.id();
            table.string("number").length(20).unique();
            table.foreign_id("account_id").nullable().constrained().null_on_delete();
            table.foreign_id("contact_id").nullable().constrained().null_on_delete();
            table.foreign_id("deal_id").nullable().constrained().null_on_delete();
            table.string("status").length(20).default("draft").index();
            // approved or rejected; cleared when the quote is edited...
            table.string("approval_decision").length(20).nullable();
            table.text("approval_note").nullable();
            table.foreign_id("approval_by").nullable().references("users").null_on_delete();
            table.timestamp("approval_at").nullable();
            table.date("valid_until").nullable();
            table.text("notes").nullable();
            table.decimal("subtotal", 14, 2).default(0);
            table.decimal("discount_total", 14, 2).default(0);
            table.decimal("tax_total", 14, 2).default(0);
            table.decimal("total", 14, 2).default(0);
            table.foreign_id("owner_id").references("users").restrict_on_delete();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("quote_items", |table| {
            table.id();
            table.foreign_id("quote_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").nullable().constrained().null_on_delete();
            table.small_integer("position").unsigned();
            table.string("description");
            table.decimal("quantity", 12, 2);
            table.decimal("unit_price", 14, 2);
            table.decimal("discount_percent", 5, 2).default(0);
            table.decimal("tax_rate", 5, 2).default(0);
            table.decimal("line_total", 14, 2);
            table.timestamps();
        })
        .await
}
