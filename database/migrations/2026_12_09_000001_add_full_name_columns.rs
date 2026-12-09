use laravel::db::Transaction;

/// The PHP models appended `full_name` to every serialization (including nested relations); a generated column
/// gives the same field on every model load, and makes it searchable and sortable.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for table in ["contacts", "leads"] {
        let sql = format!(
            "ALTER TABLE {table} ADD full_name VARCHAR(511) GENERATED ALWAYS AS (TRIM(CONCAT(first_name, ' ', last_name))) VIRTUAL"
        );
        tx.query(laravel::db::AssertSqlSafe(sql)).statement().await?;
    }

    Ok(())
}
