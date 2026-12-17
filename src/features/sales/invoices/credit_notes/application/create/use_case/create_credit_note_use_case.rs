use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::credit_notes::application::create::request::create_credit_note_request::CreateCreditNoteRequest;
use crate::features::sales::invoices::credit_notes::application::dto::response::credit_note_response::CreditNoteResponse;
use crate::features::sales::invoices::credit_notes::application::mappers::credit_note_mapper::CreditNoteMapper;
use crate::features::sales::invoices::credit_notes::domain::{
    entity::credit_note::CreditNote,
    exceptions::CreditNoteError,
    repository::credit_note_repository::CreditNoteRepository,
};

pub async fn recalculate_invoice_status(invoice_id: Uuid) -> Result<(), CreditNoteError> {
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
        "SELECT COALESCE((SELECT SUM(allocated_amount) FROM payment_allocations WHERE invoice_id = {invoice_id}), 0)::float8 AS paid"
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
    db::query!(
        "UPDATE invoices SET status = {new_status}, updated_at = CURRENT_TIMESTAMP WHERE id = {invoice_id}"
    )
    .update()
    .await?;
    Ok(())
}

pub struct CreateCreditNoteUseCase<R: CreditNoteRepository> {
    repository: R,
}

impl<R: CreditNoteRepository> CreateCreditNoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        request: CreateCreditNoteRequest,
        authenticated_user_id: Uuid,
    ) -> Result<CreditNoteResponse, CreditNoteError> {
        let customer_id = request
            .customer_id
            .ok_or_else(|| CreditNoteError::Validation("Customer is required".into()))?;
        let invoice_id = request
            .invoice_id
            .ok_or_else(|| CreditNoteError::Validation("Invoice is required".into()))?;
        let amount = request
            .amount
            .ok_or_else(|| CreditNoteError::Validation("Amount is required".into()))?;
        if amount <= 0.0 {
            return Err(CreditNoteError::Validation(
                "Amount must be greater than zero".into(),
            ));
        }
        let reason = request
            .reason
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| CreditNoteError::Validation("Reason is required".into()))?;
        if reason.chars().count() > 500 {
            return Err(CreditNoteError::Validation(
                "Reason must be at most 500 characters".into(),
            ));
        }

        let invoice: Option<(String, String)> = db::query!(
            "SELECT invoice_number, status FROM invoices WHERE id = {invoice_id}"
        )
        .select_one_as()
        .await?;
        let Some((invoice_number, invoice_status)) = invoice else {
            return Err(CreditNoteError::Validation(format!(
                "Invoice not found: {invoice_id}"
            )));
        };
        if invoice_status == "CANCELLED" || invoice_status == "FULLY_RETURNED" {
            return Err(CreditNoteError::InvalidState(format!(
                "Cannot create credit note for invoice {invoice_number}. Current status: {}",
                crate::features::sales::invoices::invoices::domain::exceptions::status_label(&invoice_status)
            )));
        }

        let year: Option<i32> = db::query!("SELECT EXTRACT(YEAR FROM CURRENT_DATE)::int AS year")
            .scalar::<i32>()
            .await?;
        let year = year.unwrap_or(0);
        let sequence = self.repository.next_sequence_for_year(year).await?;
        let note_number = format!("CN-{year}-{sequence:04}");
        let note = CreditNote::create(
            note_number,
            customer_id,
            invoice_id,
            amount,
            reason,
            authenticated_user_id,
            "User".into(),
        )?;
        let saved = self.repository.save(&note).await?;
        recalculate_invoice_status(invoice_id).await?;
        Ok(CreditNoteMapper::to_response(&saved, None, None, None))
    }
}
