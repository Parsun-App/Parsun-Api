use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::application::debit_notes::create::request::create_debit_note_request::CreateDebitNoteRequest;
use crate::features::sales::invoices::application::debit_notes::dto::response::debit_note_response::DebitNoteResponse;
use crate::features::sales::invoices::application::debit_notes::mappers::debit_note_mapper::DebitNoteMapper;
use crate::features::sales::invoices::application::services::invoice_status_service::recalculate_invoice_status;
use crate::features::sales::invoices::domain::{
    entity::debit_note::DebitNote,
    exceptions::{status_label, DebitNoteError},
    repository::debit_note_repository::DebitNoteRepository,
    services::invoice_operation_policy,
};

pub struct CreateDebitNoteUseCase<R: DebitNoteRepository> {
    repository: R,
}

impl<R: DebitNoteRepository> CreateDebitNoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        invoice_id: Uuid,
        request: CreateDebitNoteRequest,
        authenticated_user_id: Uuid,
    ) -> Result<DebitNoteResponse, DebitNoteError> {
        let amount = request
            .amount
            .ok_or_else(|| DebitNoteError::Validation("Amount is required".into()))?;
        if amount <= 0.0 {
            return Err(DebitNoteError::Validation(
                "Amount must be greater than zero".into(),
            ));
        }
        let reason = request
            .reason
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| DebitNoteError::Validation("Reason is required".into()))?;
        if reason.chars().count() > 500 {
            return Err(DebitNoteError::Validation(
                "Reason must be at most 500 characters".into(),
            ));
        }

        let invoice: Option<(String, String, Uuid)> = db::query!(
            "SELECT invoice_number, status, customer_id FROM invoices WHERE id = {invoice_id}"
        )
        .select_one_as()
        .await?;
        let Some((invoice_number, invoice_status, customer_id)) = invoice else {
            return Err(DebitNoteError::NotFound(invoice_id));
        };
        if !invoice_operation_policy::allows_notes(&invoice_status) {
            return Err(DebitNoteError::InvalidState(format!(
                "Cannot create debit note for invoice {invoice_number}. Current status: {}",
                status_label(&invoice_status)
            )));
        }

        let year: Option<i32> = db::query!("SELECT EXTRACT(YEAR FROM CURRENT_DATE)::int AS year")
            .scalar::<i32>()
            .await?;
        let year = year.unwrap_or(0);
        let sequence = self.repository.next_sequence_for_year(year).await?;
        let note_number = format!("DN-{year}-{sequence:04}");
        let note = DebitNote::create(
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
            .map_err(DebitNoteError::from)?;
        Ok(DebitNoteMapper::to_response(
            &saved,
            None,
            None,
            Some(invoice_number),
        ))
    }
}
