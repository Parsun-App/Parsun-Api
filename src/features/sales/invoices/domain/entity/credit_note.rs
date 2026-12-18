use uuid::Uuid;

use crate::features::sales::invoices::domain::exceptions::CreditNoteError;

#[derive(Debug, Clone, PartialEq)]
pub struct CreditNote {
    id: Uuid,
    note_number: String,
    customer_id: Uuid,
    invoice_id: Uuid,
    amount: f64,
    reason: String,
    created_by: Uuid,
    created_by_name: String,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone)]
pub struct CreditNoteProjection {
    pub id: Uuid,
    pub note_number: String,
    pub customer_id: Uuid,
    pub customer_name: Option<String>,
    pub customer_rif: Option<String>,
    pub invoice_id: Uuid,
    pub invoice_number: Option<String>,
    pub amount: f64,
    pub reason: String,
    pub created_by: Uuid,
    pub created_by_name: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone)]
pub struct CreditNoteListFilters {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    pub invoice_id: Option<Uuid>,
    pub search: Option<String>,
    pub page: i64,
    pub size: i64,
    pub order_by: String,
    pub order_dir: String,
}

impl CreditNote {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        note_number: String,
        customer_id: Uuid,
        invoice_id: Uuid,
        amount: f64,
        reason: String,
        created_by: Uuid,
        created_by_name: String,
    ) -> Result<Self, CreditNoteError> {
        if amount <= 0.0 {
            return Err(CreditNoteError::Validation("Amount must be greater than zero".into()));
        }
        if reason.trim().is_empty() {
            return Err(CreditNoteError::Validation("Reason cannot be blank".into()));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            note_number,
            customer_id,
            invoice_id,
            amount,
            reason,
            created_by,
            created_by_name,
            created_at: String::new(),
            updated_at: String::new(),
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn reconstitute(
        id: Uuid,
        note_number: String,
        customer_id: Uuid,
        invoice_id: Uuid,
        amount: f64,
        reason: String,
        created_by: Uuid,
        created_by_name: String,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            note_number,
            customer_id,
            invoice_id,
            amount,
            reason,
            created_by,
            created_by_name,
            created_at,
            updated_at,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn note_number(&self) -> &str {
        &self.note_number
    }
    pub fn customer_id(&self) -> Uuid {
        self.customer_id
    }
    pub fn invoice_id(&self) -> Uuid {
        self.invoice_id
    }
    pub fn amount(&self) -> f64 {
        self.amount
    }
    pub fn reason(&self) -> &str {
        &self.reason
    }
    pub fn created_by(&self) -> Uuid {
        self.created_by
    }
    pub fn created_by_name(&self) -> &str {
        &self.created_by_name
    }
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
    pub fn updated_at(&self) -> &str {
        &self.updated_at
    }
}
