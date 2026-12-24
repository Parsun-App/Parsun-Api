use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::application::credit_notes::create::request::create_credit_note_request::CreateCreditNoteRequest;
use crate::features::sales::invoices::application::credit_notes::dto::response::credit_note_response::CreditNoteResponse;
use crate::features::sales::invoices::application::credit_notes::mappers::credit_note_mapper::CreditNoteMapper;
use crate::features::sales::invoices::application::services::invoice_status_service::recalculate_invoice_status;
use crate::features::sales::invoices::domain::{
    entity::credit_note::CreditNote,
    exceptions::{CreditNoteError, status_label},
    repository::credit_note_repository::CreditNoteRepository,
    services::invoice_operation_policy,
};

pub struct CreateCreditNoteUseCase<R: CreditNoteRepository> {
    repository: R,
}

impl<R: CreditNoteRepository> CreateCreditNoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        invoice_id: Uuid,
        request: CreateCreditNoteRequest,
        authenticated_user_id: Uuid,
    ) -> Result<CreditNoteResponse, CreditNoteError> {
        let amount = request
            .amount
            .ok_or_else(|| CreditNoteError::Validation("Amount is required".into()))?;
        if amount <= 0.0 {
            return Err(CreditNoteError::Validation("Amount must be greater than zero".into()));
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

        let invoice: Option<(String, String, Uuid, f64, f64, f64, f64)> = db::query!(
            "SELECT i.invoice_number, i.status, i.customer_id,
                    i.subtotal::float8 AS subtotal,
                    i.returned_total::float8 AS returned_total,
                    COALESCE((SELECT SUM(cn.amount) FROM credit_notes cn WHERE cn.invoice_id = i.id), 0)::float8 AS credits,
                    COALESCE((SELECT SUM(dn.amount) FROM debit_notes dn WHERE dn.invoice_id = i.id), 0)::float8 AS debits
             FROM invoices i WHERE i.id = {invoice_id}"
        )
        .select_one_as()
        .await?;
        let Some((invoice_number, invoice_status, customer_id, subtotal, returned_total, credits, debits)) = invoice
        else {
            return Err(CreditNoteError::NotFound(invoice_id));
        };
        if !invoice_operation_policy::allows_notes(&invoice_status) {
            return Err(CreditNoteError::InvalidState(format!(
                "Cannot create credit note for invoice {invoice_number}. Current status: {}",
                status_label(&invoice_status)
            )));
        }
        let effective_total = (subtotal - returned_total - credits + debits).max(0.0);
        if effective_total <= 0.005 {
            return Err(CreditNoteError::Validation(
                "Invoice has no remaining amount available for a credit note".into(),
            ));
        }
        if amount > effective_total + 0.005 {
            return Err(CreditNoteError::Validation(format!(
                "Credit note amount cannot exceed the invoice total ({effective_total:.2})"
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
        recalculate_invoice_status(invoice_id)
            .await
            .map_err(CreditNoteError::from)?;
        Ok(CreditNoteMapper::to_response(&saved, None, None, Some(invoice_number)))
    }
}
