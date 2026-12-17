use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        "CREATE INDEX IF NOT EXISTS idx_pla_warehouse_line ON purchase_line_allocations (warehouse_id, purchase_line_id)",
        "CREATE INDEX IF NOT EXISTS idx_prla_warehouse_line ON purchase_return_line_allocations (warehouse_id, purchase_return_line_id)",
        "CREATE INDEX IF NOT EXISTS idx_pl_product_purchase ON purchase_lines (product_id, purchase_id)",
        "CREATE INDEX IF NOT EXISTS idx_prl_product_line ON purchase_return_lines (product_id, purchase_line_id)",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
