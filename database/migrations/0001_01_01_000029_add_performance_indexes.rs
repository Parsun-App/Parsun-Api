use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("invoices", |table| {
            table.index(["customer_id", "status", "created_at"]).name("idx_invoices_customer_status_created");
        })
        .await?;
    tx.schema()
        .alter("invoices", |table| {
            table.index(["status", "created_at"]).name("idx_invoices_status_created");
        })
        .await?;
    tx.schema()
        .alter("invoices", |table| {
            table.index(["status", "due_date"]).name("idx_invoices_status_due");
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            table.index(["customer_id", "payment_date"]).name("idx_payments_customer_date");
        })
        .await?;
    Ok(())
}
