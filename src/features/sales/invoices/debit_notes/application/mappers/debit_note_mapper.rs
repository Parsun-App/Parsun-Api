use crate::features::sales::invoices::debit_notes::application::dto::response::debit_note_response::DebitNoteResponse;
use crate::features::sales::invoices::debit_notes::domain::entity::debit_note::{DebitNote, DebitNoteProjection};

pub struct DebitNoteMapper;

impl DebitNoteMapper {
    pub fn to_response(
        note: &DebitNote,
        customer_name: Option<String>,
        customer_rif: Option<String>,
        invoice_number: Option<String>,
    ) -> DebitNoteResponse {
        DebitNoteResponse {
            id: note.id(),
            note_number: note.note_number().to_owned(),
            customer_id: note.customer_id(),
            customer_name,
            customer_rif,
            invoice_id: note.invoice_id(),
            invoice_number,
            amount: note.amount(),
            reason: note.reason().to_owned(),
            created_by: note.created_by(),
            created_by_name: note.created_by_name().to_owned(),
            created_at: note.created_at().to_owned(),
            updated_at: note.updated_at().to_owned(),
        }
    }

    pub fn to_projection_response(projection: &DebitNoteProjection) -> DebitNoteResponse {
        DebitNoteResponse {
            id: projection.id,
            note_number: projection.note_number.clone(),
            customer_id: projection.customer_id,
            customer_name: projection.customer_name.clone(),
            customer_rif: projection.customer_rif.clone(),
            invoice_id: projection.invoice_id,
            invoice_number: projection.invoice_number.clone(),
            amount: projection.amount,
            reason: projection.reason.clone(),
            created_by: projection.created_by,
            created_by_name: projection.created_by_name.clone(),
            created_at: projection.created_at.clone(),
            updated_at: projection.updated_at.clone(),
        }
    }
}
