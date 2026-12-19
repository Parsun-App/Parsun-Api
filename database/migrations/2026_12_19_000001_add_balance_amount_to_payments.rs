use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE payments ADD COLUMN IF NOT EXISTS balance_amount NUMERIC(15,2) NOT NULL DEFAULT 0.00",
    )
    .statement()
    .await?;
    Ok(())
}
