use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("invoices", |table| {
            table.index(["status", "issue_date"]).name("idx_invoices_status_issue_date");
        })
        .await?;
    tx.schema()
        .alter("invoices", |table| {
            table.index(["issue_date"]).name("idx_invoices_issue_date");
        })
        .await?;
    tx.schema()
        .alter("invoices", |table| {
            table.index(["customer_id", "status", "issue_date"]).name("idx_invoices_customer_status_issue_date");
        })
        .await?;
    tx.schema()
        .alter("invoice_lines", |table| {
            table.index(["product_id", "invoice_id"]).name("idx_invoice_lines_product_invoice");
        })
        .await?;
    Ok(())
}
