use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("warehouse_stock", |table| {
            table.decimal("minimum_stock", 15, 4).default("0.0000");
        })
        .await?;
    Ok(())
}
