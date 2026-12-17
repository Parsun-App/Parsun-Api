use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE warehouses DROP COLUMN IF EXISTS state, DROP COLUMN IF EXISTS municipality",
    )
    .statement()
    .await?;
    Ok(())
}
