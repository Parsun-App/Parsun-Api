use uuid::Uuid;

use crate::features::sales::quotes::domain::exceptions::QuoteError;

use super::quote_line::QuoteLine;

#[derive(Debug, Clone, PartialEq)]
pub struct Quote {
    id: Uuid,
    quote_number: String,
    customer_id: Uuid,
    customer_name: String,
    customer_rif: String,
    created_by: Option<Uuid>,
    created_by_name: Option<String>,
    status: String,
    expiry_date: Option<String>,
    notes: Option<String>,
    subtotal: f64,
    order_id: Option<Uuid>,
    order_number: Option<String>,
    invoice_id: Option<Uuid>,
    invoice_number: Option<String>,
    cancelled_at: Option<String>,
    cancelled_reason: Option<String>,
    lines: Vec<QuoteLine>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone)]
pub struct QuoteListProjection {
    pub id: Uuid,
    pub quote_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub customer_rif: String,
    pub status: String,
    pub expiry_date: Option<String>,
    pub subtotal: f64,
    pub created_by: Option<Uuid>,
    pub created_by_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub stock_assigned: bool,
}

#[derive(Debug, Clone)]
pub struct QuoteListFilters {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    pub status: Option<String>,
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub search: Option<String>,
    pub page: i64,
    pub size: i64,
    pub order_by: String,
    pub order_dir: String,
    pub eligible_for_deletion_only: bool,
    pub require_stock_assigned_customer_draft: bool,
}

impl Quote {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        quote_number: String,
        customer_id: Uuid,
        customer_name: String,
        customer_rif: String,
        created_by: Option<Uuid>,
        created_by_name: Option<String>,
        expiry_date: Option<String>,
        notes: Option<String>,
        lines: Vec<QuoteLine>,
    ) -> Result<Self, QuoteError> {
        if lines.is_empty() {
            return Err(QuoteError::Validation("Quote must have at least one line".into()));
        }
        let subtotal = lines.iter().map(QuoteLine::line_total).sum();
        Ok(Self {
            id: Uuid::new_v4(),
            quote_number,
            customer_id,
            customer_name,
            customer_rif,
            created_by,
            created_by_name,
            status: "DRAFT".into(),
            expiry_date,
            notes,
            subtotal,
            order_id: None,
            order_number: None,
            invoice_id: None,
            invoice_number: None,
            cancelled_at: None,
            cancelled_reason: None,
            lines,
            created_at: String::new(),
            updated_at: String::new(),
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn reconstitute(
        id: Uuid,
        quote_number: String,
        customer_id: Uuid,
        customer_name: String,
        customer_rif: String,
        created_by: Option<Uuid>,
        created_by_name: Option<String>,
        status: String,
        expiry_date: Option<String>,
        notes: Option<String>,
        subtotal: f64,
        order_id: Option<Uuid>,
        order_number: Option<String>,
        invoice_id: Option<Uuid>,
        invoice_number: Option<String>,
        cancelled_at: Option<String>,
        cancelled_reason: Option<String>,
        lines: Vec<QuoteLine>,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            quote_number,
            customer_id,
            customer_name,
            customer_rif,
            created_by,
            created_by_name,
            status,
            expiry_date,
            notes,
            subtotal,
            order_id,
            order_number,
            invoice_id,
            invoice_number,
            cancelled_at,
            cancelled_reason,
            lines,
            created_at,
            updated_at,
        }
    }

    pub fn replace_lines(&mut self, lines: Vec<QuoteLine>) -> Result<(), QuoteError> {
        if !self.can_be_modified() {
            return Err(QuoteError::State("Quote can only be modified in DRAFT status".into()));
        }
        self.subtotal = lines.iter().map(QuoteLine::line_total).sum();
        self.lines = lines;
        Ok(())
    }

    pub fn cancel(&mut self, reason: &str) -> Result<(), QuoteError> {
        if reason.trim().is_empty() {
            return Err(QuoteError::Validation(
                "Cancellation reason must not be null or blank".into(),
            ));
        }
        if !self.can_be_modified() {
            return Err(QuoteError::State(format!(
                "Cannot transition from {} to CANCELLED",
                self.status
            )));
        }
        self.status = "CANCELLED".into();
        self.cancelled_reason = Some(reason.to_owned());
        Ok(())
    }

    pub fn mark_converted_to_order(&mut self, order_id: Uuid, order_number: String) -> Result<(), QuoteError> {
        if !self.can_be_modified() {
            return Err(QuoteError::State(format!(
                "Cannot transition from {} to CONVERTED_TO_ORDER",
                self.status
            )));
        }
        self.status = "CONVERTED_TO_ORDER".into();
        self.order_id = Some(order_id);
        self.order_number = Some(order_number);
        Ok(())
    }

    pub fn mark_converted_to_invoice(&mut self, invoice_id: Uuid, invoice_number: String) -> Result<(), QuoteError> {
        if !self.can_be_modified() {
            return Err(QuoteError::State(format!(
                "Cannot transition from {} to CONVERTED_TO_INVOICE",
                self.status
            )));
        }
        self.status = "CONVERTED_TO_INVOICE".into();
        self.invoice_id = Some(invoice_id);
        self.invoice_number = Some(invoice_number);
        Ok(())
    }

    pub fn can_be_modified(&self) -> bool {
        self.status == "DRAFT" || self.status == "CUSTOMER_DRAFT"
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn quote_number(&self) -> &str {
        &self.quote_number
    }
    pub fn customer_id(&self) -> Uuid {
        self.customer_id
    }
    pub fn customer_name(&self) -> &str {
        &self.customer_name
    }
    pub fn customer_rif(&self) -> &str {
        &self.customer_rif
    }
    pub fn created_by(&self) -> Option<Uuid> {
        self.created_by
    }
    pub fn created_by_name(&self) -> Option<&str> {
        self.created_by_name.as_deref()
    }
    pub fn status(&self) -> &str {
        &self.status
    }
    pub fn expiry_date(&self) -> Option<&str> {
        self.expiry_date.as_deref()
    }
    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }
    pub fn subtotal(&self) -> f64 {
        self.subtotal
    }
    pub fn order_id(&self) -> Option<Uuid> {
        self.order_id
    }
    pub fn order_number(&self) -> Option<&str> {
        self.order_number.as_deref()
    }
    pub fn invoice_id(&self) -> Option<Uuid> {
        self.invoice_id
    }
    pub fn invoice_number(&self) -> Option<&str> {
        self.invoice_number.as_deref()
    }
    pub fn cancelled_at(&self) -> Option<&str> {
        self.cancelled_at.as_deref()
    }
    pub fn cancelled_reason(&self) -> Option<&str> {
        self.cancelled_reason.as_deref()
    }
    pub fn lines(&self) -> &[QuoteLine] {
        &self.lines
    }
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
    pub fn updated_at(&self) -> &str {
        &self.updated_at
    }
}
