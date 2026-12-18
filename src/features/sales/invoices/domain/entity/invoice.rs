use uuid::Uuid;

use crate::features::sales::invoices::domain::exceptions::InvoiceError;

use super::credit_note::CreditNote;
use super::debit_note::DebitNote;
use super::invoice_line::InvoiceLine;
use super::r#return::Return;

#[derive(Debug, Clone, PartialEq)]
pub struct Invoice {
    id: Uuid,
    invoice_number: String,
    order_id: Option<Uuid>,
    order_number: Option<String>,
    order_ids: Vec<Uuid>,
    quote_ids: Vec<Uuid>,
    customer_id: Uuid,
    customer_name: String,
    customer_rif: String,
    created_by: Uuid,
    created_by_name: String,
    status: String,
    payment_type: String,
    notes: Option<String>,
    subtotal: f64,
    returned_total: f64,
    return_status: Option<String>,
    cancelled_at: Option<String>,
    cancelled_reason: Option<String>,
    issue_date: String,
    due_date: String,
    lines: Vec<InvoiceLine>,
    credit_notes: Vec<CreditNote>,
    debit_notes: Vec<DebitNote>,
    returns: Vec<Return>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone)]
pub struct InvoiceListProjection {
    pub id: Uuid,
    pub invoice_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub status: String,
    pub payment_type: String,
    pub subtotal: f64,
    pub returned_total: f64,
    pub return_status: Option<String>,
    pub order_id: Option<Uuid>,
    pub order_number: Option<String>,
    pub created_at: String,
    pub issue_date: String,
    pub due_date: String,
    pub line_count: i64,
    pub paid_amount: f64,
    pub credit_applied: f64,
    pub debit_applied: f64,
    pub overdue: bool,
}

#[derive(Debug, Clone)]
pub struct InvoiceListFilters {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    pub statuses: Option<String>,
    pub search: Option<String>,
    pub return_status: Option<String>,
    pub due_status: Option<String>,
    pub payment_type: Option<String>,
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub page: i64,
    pub size: i64,
    pub order_by: String,
    pub order_dir: String,
}

impl Invoice {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        invoice_number: String,
        customer_id: Uuid,
        customer_name: String,
        customer_rif: String,
        created_by: Uuid,
        created_by_name: String,
        order_id: Option<Uuid>,
        order_number: Option<String>,
        order_ids: Vec<Uuid>,
        quote_ids: Vec<Uuid>,
        payment_type: String,
        notes: Option<String>,
        lines: Vec<InvoiceLine>,
        issue_date: String,
        due_date: String,
    ) -> Result<Self, InvoiceError> {
        if lines.is_empty() {
            return Err(InvoiceError::Validation("Invoice must have at least one line".into()));
        }
        let subtotal = lines.iter().map(|line| line.quantity() * line.unit_price()).sum();
        Ok(Self {
            id: Uuid::new_v4(),
            invoice_number,
            order_id,
            order_number,
            order_ids,
            quote_ids,
            customer_id,
            customer_name,
            customer_rif,
            created_by,
            created_by_name,
            status: "DRAFT".into(),
            payment_type,
            notes,
            subtotal,
            returned_total: 0.0,
            return_status: None,
            cancelled_at: None,
            cancelled_reason: None,
            issue_date,
            due_date,
            lines,
            credit_notes: Vec::new(),
            debit_notes: Vec::new(),
            returns: Vec::new(),
            created_at: String::new(),
            updated_at: String::new(),
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn reconstitute(
        id: Uuid,
        invoice_number: String,
        order_id: Option<Uuid>,
        order_number: Option<String>,
        order_ids: Vec<Uuid>,
        quote_ids: Vec<Uuid>,
        customer_id: Uuid,
        customer_name: String,
        customer_rif: String,
        created_by: Uuid,
        created_by_name: String,
        status: String,
        payment_type: String,
        notes: Option<String>,
        subtotal: f64,
        returned_total: f64,
        return_status: Option<String>,
        cancelled_at: Option<String>,
        cancelled_reason: Option<String>,
        issue_date: String,
        due_date: String,
        lines: Vec<InvoiceLine>,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            invoice_number,
            order_id,
            order_number,
            order_ids,
            quote_ids,
            customer_id,
            customer_name,
            customer_rif,
            created_by,
            created_by_name,
            status,
            payment_type,
            notes,
            subtotal,
            returned_total,
            return_status,
            cancelled_at,
            cancelled_reason,
            issue_date,
            due_date,
            lines,
            credit_notes: Vec::new(),
            debit_notes: Vec::new(),
            returns: Vec::new(),
            created_at,
            updated_at,
        }
    }

    pub fn update(
        &mut self,
        payment_type: String,
        notes: Option<String>,
        lines: Vec<InvoiceLine>,
    ) -> Result<(), InvoiceError> {
        if self.status != "DRAFT" {
            return Err(InvoiceError::InvalidState("Only DRAFT invoices can be updated".into()));
        }
        if lines.is_empty() {
            return Err(InvoiceError::Validation("Invoice must have at least one line".into()));
        }
        self.payment_type = payment_type;
        self.notes = notes;
        self.subtotal = lines.iter().map(|line| line.quantity() * line.unit_price()).sum();
        self.lines = lines;
        Ok(())
    }

    pub fn update_dates(&mut self, issue_date: String, due_date: String) -> Result<(), InvoiceError> {
        if self.status != "DRAFT" {
            return Err(InvoiceError::InvalidState("Only DRAFT invoices can be updated".into()));
        }
        if due_date < issue_date {
            return Err(InvoiceError::Validation("Due date cannot be before issue date".into()));
        }
        self.issue_date = issue_date;
        self.due_date = due_date;
        Ok(())
    }

    pub fn confirm(&mut self) -> Result<(), InvoiceError> {
        if self.status != "DRAFT" {
            return Err(InvoiceError::InvalidState(
                "Only DRAFT invoices can be confirmed".into(),
            ));
        }
        self.status = if self.payment_type == "CASH" {
            "PAID".into()
        } else {
            "PENDING_PAYMENT".into()
        };
        Ok(())
    }

    pub fn cancel(&mut self, reason: &str) -> Result<(), InvoiceError> {
        if self.status == "CANCELLED" {
            return Err(InvoiceError::InvalidState("Invoice is already cancelled".into()));
        }
        if self.status == "FULLY_RETURNED" {
            return Err(InvoiceError::InvalidState(
                "Cannot cancel an invoice that is FULLY_RETURNED".into(),
            ));
        }
        if reason.trim().is_empty() {
            return Err(InvoiceError::Validation("Cancellation reason cannot be blank".into()));
        }
        self.status = "CANCELLED".into();
        self.cancelled_reason = Some(reason.to_owned());
        Ok(())
    }

    pub fn ensure_deletable(&self) -> Result<(), InvoiceError> {
        if self.status != "DRAFT" {
            return Err(InvoiceError::InvalidState("Only DRAFT invoices can be deleted".into()));
        }
        Ok(())
    }

    pub fn calculate_total(&self, credit_applied: f64, debit_applied: f64) -> f64 {
        if self.return_status.as_deref() == Some("FULL") {
            return 0.0;
        }
        self.subtotal - self.returned_total - credit_applied + debit_applied
    }

    pub fn with_children(
        mut self,
        credit_notes: Vec<CreditNote>,
        debit_notes: Vec<DebitNote>,
        returns: Vec<Return>,
    ) -> Self {
        self.credit_notes = credit_notes;
        self.debit_notes = debit_notes;
        self.returns = returns;
        self
    }

    pub fn ensure_accepts_adjustments(&self) -> Result<(), InvoiceError> {
        if self.status == "CANCELLED" || self.status == "FULLY_RETURNED" {
            return Err(InvoiceError::InvalidState(format!(
                "Invoice {} does not accept adjustments in status {}",
                self.invoice_number, self.status
            )));
        }
        Ok(())
    }

    pub fn add_credit_note(&mut self, note: CreditNote) -> Result<(), InvoiceError> {
        self.ensure_accepts_adjustments()?;
        self.credit_notes.push(note);
        Ok(())
    }

    pub fn add_debit_note(&mut self, note: DebitNote) -> Result<(), InvoiceError> {
        self.ensure_accepts_adjustments()?;
        self.debit_notes.push(note);
        Ok(())
    }

    pub fn add_return(&mut self, returned: Return) -> Result<(), InvoiceError> {
        if self.status == "CANCELLED" || self.status == "FULLY_RETURNED" {
            return Err(InvoiceError::InvalidState(format!(
                "Invoice {} does not accept returns in status {}",
                self.invoice_number, self.status
            )));
        }
        self.returns.push(returned);
        Ok(())
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn invoice_number(&self) -> &str {
        &self.invoice_number
    }
    pub fn order_id(&self) -> Option<Uuid> {
        self.order_id
    }
    pub fn order_number(&self) -> Option<&str> {
        self.order_number.as_deref()
    }
    pub fn order_ids(&self) -> &[Uuid] {
        &self.order_ids
    }
    pub fn quote_ids(&self) -> &[Uuid] {
        &self.quote_ids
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
    pub fn created_by(&self) -> Uuid {
        self.created_by
    }
    pub fn created_by_name(&self) -> &str {
        &self.created_by_name
    }
    pub fn status(&self) -> &str {
        &self.status
    }
    pub fn payment_type(&self) -> &str {
        &self.payment_type
    }
    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }
    pub fn subtotal(&self) -> f64 {
        self.subtotal
    }
    pub fn returned_total(&self) -> f64 {
        self.returned_total
    }
    pub fn return_status(&self) -> Option<&str> {
        self.return_status.as_deref()
    }
    pub fn cancelled_at(&self) -> Option<&str> {
        self.cancelled_at.as_deref()
    }
    pub fn cancelled_reason(&self) -> Option<&str> {
        self.cancelled_reason.as_deref()
    }
    pub fn issue_date(&self) -> &str {
        &self.issue_date
    }
    pub fn due_date(&self) -> &str {
        &self.due_date
    }
    pub fn lines(&self) -> &[InvoiceLine] {
        &self.lines
    }
    pub fn credit_notes(&self) -> &[CreditNote] {
        &self.credit_notes
    }
    pub fn debit_notes(&self) -> &[DebitNote] {
        &self.debit_notes
    }
    pub fn returns(&self) -> &[Return] {
        &self.returns
    }
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
    pub fn updated_at(&self) -> &str {
        &self.updated_at
    }
}
