use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("personal_access_tokens", |table| {
            table.id();
            table.morphs("tokenable");
            table.text("name");
            // SHA-256 of the token's secret part...
            table.string("token").length(64).unique();
            table.text("abilities").nullable();
            table.timestamp("last_used_at").nullable();
            table.timestamp("expires_at").nullable().index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("webhooks", |table| {
            table.id();
            table.string("url").length(2048);
            table.json("events");
            // Encrypted; signs each delivery (X-OricCRM-Signature)...
            table.text("secret");
            table.boolean("active").default(true);
            table.small_integer("last_status").unsigned().nullable();
            table.string("last_error").length(500).nullable();
            table.timestamp("last_sent_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("mailboxes", |table| {
            table.id();
            table.string("name");
            table.string("host");
            table.small_integer("port").unsigned().default(993);
            table.string("encryption").length(10).default("ssl");
            table.string("username");
            // Encrypted (an app password for Gmail and most providers)...
            table.text("password");
            table.string("folder").default("INBOX");
            table.boolean("create_cases").default(false);
            table.boolean("draft_quotes").default(false);
            table.foreign_id("owner_id").references("users").restrict_on_delete();
            table.text("allowed_domains").nullable();
            table.text("blocked_domains").nullable();
            table.boolean("active").default(false);
            table.big_integer("last_uid").unsigned().nullable();
            table.timestamp("last_synced_at").nullable();
            table.string("last_error").length(500).nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("inbound_emails", |table| {
            table.id();
            table.foreign_id("mailbox_id").constrained().cascade_on_delete();
            table.string("message_id").unique();
            table.string("in_reply_to").nullable().index();
            table.text("references").nullable();
            table.string("from_email").index();
            table.string("from_name").nullable();
            table.string("subject").nullable();
            table.medium_text("body").nullable();
            table.timestamp("received_at").index();
            // matched, unmatched or ignored...
            table.string("status").length(20).index();
            table.foreign_id("contact_id").nullable().constrained().null_on_delete();
            table.foreign_id("account_id").nullable().constrained().null_on_delete();
            table.foreign_id("lead_id").nullable().constrained().null_on_delete();
            table.foreign_id("support_case_id").nullable().constrained().null_on_delete();
            table.foreign_id("quote_id").nullable().constrained().null_on_delete();
            // pending, drafted, not_quote, failed or skipped...
            table.string("ai_status").length(20).nullable().index();
            table.decimal("ai_confidence", 4, 3).nullable();
            table.integer("ai_input_tokens").unsigned().nullable();
            table.integer("ai_output_tokens").unsigned().nullable();
            table.decimal("ai_cost", 10, 6).nullable();
            table.string("ai_error").length(500).nullable();
            table.timestamps();
        })
        .await
}
