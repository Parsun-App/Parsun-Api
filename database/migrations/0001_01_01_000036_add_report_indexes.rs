use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        "CREATE INDEX IF NOT EXISTS idx_products_report_category_name ON products (category_id, name)",
        "CREATE INDEX IF NOT EXISTS idx_products_report_active_category ON products (active, category_id)",
        "CREATE INDEX IF NOT EXISTS idx_ws_product_quantity ON warehouse_stock (product_id, quantity)",
        "CREATE INDEX IF NOT EXISTS idx_ws_warehouse_quantity ON warehouse_stock (warehouse_id, quantity)",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
