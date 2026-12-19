use uuid::Uuid;

use crate::features::sales::orders::domain::exceptions::OrderError;

use super::order_line::OrderLine;

#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    id: Uuid,
    order_number: String,
    customer_id: Uuid,
    customer_name: String,
    customer_rif: String,
    created_by: Option<Uuid>,
    created_by_name: Option<String>,
    status: String,
    notes: Option<String>,
    subtotal: f64,
    invoice_id: Option<Uuid>,
    invoice_number: Option<String>,
    cancelled_at: Option<String>,
    cancelled_reason: Option<String>,
    lines: Vec<OrderLine>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone)]
pub struct OrderListProjection {
    pub id: Uuid,
    pub order_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub status: String,
    pub subtotal: f64,
    pub line_count: i64,
    pub invoice_id: Option<Uuid>,
    pub created_at: String,
    pub stock_assigned: bool,
}

#[allow(clippy::too_many_arguments)]
pub struct OrderListFilters {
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
    pub require_stock_assigned_customer_draft: bool,
}

impl Order {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        order_number: String,
        customer_id: Uuid,
        customer_name: String,
        customer_rif: String,
        created_by: Option<Uuid>,
        created_by_name: Option<String>,
        notes: Option<String>,
        lines: Vec<OrderLine>,
    ) -> Result<Self, OrderError> {
        if lines.is_empty() {
            return Err(OrderError::Validation("Order must have at least one line".into()));
        }
        let subtotal = lines.iter().map(OrderLine::line_total).sum();
        Ok(Self {
            id: Uuid::new_v4(),
            order_number,
            customer_id,
            customer_name,
            customer_rif,
            created_by,
            created_by_name,
            status: "DRAFT".into(),
            notes,
            subtotal,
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
        order_number: String,
        customer_id: Uuid,
        customer_name: String,
        customer_rif: String,
        created_by: Option<Uuid>,
        created_by_name: Option<String>,
        status: String,
        notes: Option<String>,
        subtotal: f64,
        invoice_id: Option<Uuid>,
        invoice_number: Option<String>,
        cancelled_at: Option<String>,
        cancelled_reason: Option<String>,
        lines: Vec<OrderLine>,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            order_number,
            customer_id,
            customer_name,
            customer_rif,
            created_by,
            created_by_name,
            status,
            notes,
            subtotal,
            invoice_id,
            invoice_number,
            cancelled_at,
            cancelled_reason,
            lines,
            created_at,
            updated_at,
        }
    }

    pub fn update(&mut self, notes: Option<String>, lines: Vec<OrderLine>) -> Result<(), OrderError> {
        if !self.is_draft() {
            return Err(OrderError::InvalidState("Only DRAFT orders can be updated".into()));
        }
        if lines.is_empty() {
            return Err(OrderError::Validation("Order must have at least one line".into()));
        }
        self.notes = notes;
        self.subtotal = lines.iter().map(OrderLine::line_total).sum();
        self.lines = lines;
        Ok(())
    }

    pub fn confirm(&mut self) -> Result<(), OrderError> {
        if !self.is_draft() {
            return Err(OrderError::InvalidState("Only DRAFT orders can be confirmed".into()));
        }
        if self.status == "CUSTOMER_DRAFT" && self.lines.iter().any(|line| line.allocations().is_empty()) {
            return Err(OrderError::InvalidState(
                "Customer draft order requires warehouse stock assignment before confirmation".into(),
            ));
        }
        self.status = "CONFIRMED".into();
        Ok(())
    }

    pub fn cancel(&mut self, reason: &str) -> Result<(), OrderError> {
        if !self.is_draft() && self.status != "CONFIRMED" {
            return Err(OrderError::InvalidState(format!(
                "Only DRAFT or CONFIRMED orders can be cancelled, current: {}",
                self.status
            )));
        }
        if reason.trim().is_empty() {
            return Err(OrderError::Validation("Cancellation reason cannot be blank".into()));
        }
        self.status = "CANCELLED".into();
        self.cancelled_at = None;
        self.cancelled_reason = Some(reason.to_owned());
        Ok(())
    }

    pub fn mark_as_invoiced(&mut self, invoice_id: Uuid, invoice_number: String) -> Result<(), OrderError> {
        if self.status != "CONFIRMED" {
            return Err(OrderError::InvalidState("Only CONFIRMED orders can be invoiced".into()));
        }
        self.status = "INVOICED".into();
        self.invoice_id = Some(invoice_id);
        self.invoice_number = Some(invoice_number);
        Ok(())
    }

    pub fn ensure_deletable(&self) -> Result<(), OrderError> {
        if !self.is_draft() {
            return Err(OrderError::CannotDelete(self.id, self.status.clone()));
        }
        Ok(())
    }

    pub fn is_draft(&self) -> bool {
        self.status == "DRAFT" || self.status == "CUSTOMER_DRAFT"
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn order_number(&self) -> &str {
        &self.order_number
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
    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }
    pub fn subtotal(&self) -> f64 {
        self.subtotal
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
    pub fn lines(&self) -> &[OrderLine] {
        &self.lines
    }
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
    pub fn updated_at(&self) -> &str {
        &self.updated_at
    }
}
