use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE users ALTER COLUMN department_id DROP NOT NULL")
        .statement()
        .await?;
    Ok(())
}
