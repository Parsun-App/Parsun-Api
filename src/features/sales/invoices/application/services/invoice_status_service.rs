use laravel::db;
use uuid::Uuid;

pub async fn recalculate_invoice_status(invoice_id: Uuid) -> laravel::Result<()> {
    let row: Option<(String, f64, f64)> = db::query!(
        "SELECT status, subtotal::float8 AS subtotal, returned_total::float8 AS returned_total
         FROM invoices WHERE id = {invoice_id}"
    )
    .select_one_as()
    .await?;
    let Some((status, subtotal, returned_total)) = row else {
        return Ok(());
    };
    if status == "DRAFT" || status == "CANCELLED" || status == "FULLY_RETURNED" {
        return Ok(());
    }
    let paid: Option<f64> = db::query!(
        "SELECT COALESCE((SELECT SUM(pa.allocated_amount) FROM payment_allocations pa
            JOIN payments p ON p.id = pa.payment_id
            WHERE pa.invoice_id = {invoice_id} AND p.status NOT IN ('CANCELLED', 'REJECTED')), 0)::float8 AS paid"
    )
    .scalar::<f64>()
    .await?;
    let paid = paid.unwrap_or(0.0);
    let credits: Option<f64> = db::query!(
        "SELECT COALESCE((SELECT SUM(amount) FROM credit_notes WHERE invoice_id = {invoice_id}), 0)::float8 AS credits"
    )
    .scalar::<f64>()
    .await?;
    let credits = credits.unwrap_or(0.0);
    let debits: Option<f64> = db::query!(
        "SELECT COALESCE((SELECT SUM(amount) FROM debit_notes WHERE invoice_id = {invoice_id}), 0)::float8 AS debits"
    )
    .scalar::<f64>()
    .await?;
    let debits = debits.unwrap_or(0.0);
    let effective_total = subtotal - returned_total - credits + debits;
    let balance = effective_total - paid;
    let new_status = if balance <= 0.0 {
        "PAID"
    } else if balance < effective_total {
        "PARTIALLY_PAID"
    } else {
        "PENDING_PAYMENT"
    };
    db::query!("UPDATE invoices SET status = {new_status}, updated_at = CURRENT_TIMESTAMP WHERE id = {invoice_id}")
        .update()
        .await?;
    Ok(())
}
