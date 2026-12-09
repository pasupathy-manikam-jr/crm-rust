use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("teams", |table| {
            table.id();
            table.string("name").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            // en, ms or zh_CN; null follows the browser...
            table.string("locale").length(10).nullable();
            table.foreign_id("team_id").nullable().constrained().null_on_delete();
            // admin, sales-manager or sales-rep (the PHP app kept these in spatie/permission's tables)...
            table.string("role").length(20).nullable();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.text("two_factor_secret").nullable();
            table.text("two_factor_recovery_codes").nullable();
            table.timestamp("two_factor_confirmed_at").nullable();
            table.remember_token();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("password_reset_tokens", |table| {
            table.string("email").primary();
            table.string("token");
            table.timestamp("created_at").nullable();
        })
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
