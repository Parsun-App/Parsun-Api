use uuid::Uuid;

use crate::features::sales::invoices::domain::exceptions::ReturnError;

use super::return_line::ReturnLine;

#[derive(Debug, Clone, PartialEq)]
pub struct Return {
    id: Uuid,
    return_number: String,
    invoice_id: Uuid,
    customer_id: Uuid,
    return_type: String,
    reason: String,
    total: f64,
    created_by: Uuid,
    created_by_name: String,
    lines: Vec<ReturnLine>,
    status: String,
    cancelled_reason: Option<String>,
    cancelled_at: Option<String>,
    cancelled_by: Option<Uuid>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone)]
pub struct ReturnListProjection {
    pub id: Uuid,
    pub return_number: String,
    pub invoice_id: Uuid,
    pub invoice_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub return_type: String,
    pub reason: String,
    pub total: f64,
    pub line_count: i64,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct ReturnListFilters {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    pub invoice_id: Option<Uuid>,
    pub search: Option<String>,
    pub return_type: Option<String>,
    pub page: i64,
    pub size: i64,
    pub order_by: String,
    pub order_dir: String,
}

impl Return {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        return_number: String,
        invoice_id: Uuid,
        customer_id: Uuid,
        return_type: String,
        reason: String,
        total: f64,
        created_by: Uuid,
        created_by_name: String,
        lines: Vec<ReturnLine>,
    ) -> Result<Self, ReturnError> {
        if return_type != "AUTOMATIC" && return_type != "MANUAL" {
            return Err(ReturnError::Validation(format!("Invalid return type: {return_type}")));
        }
        if reason.trim().is_empty() {
            return Err(ReturnError::Validation("Reason is required".into()));
        }
        if lines.is_empty() {
            return Err(ReturnError::Validation("At least one return line is required".into()));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            return_number,
            invoice_id,
            customer_id,
            return_type,
            reason,
            total,
            created_by,
            created_by_name,
            lines,
            status: "ACTIVE".to_owned(),
            cancelled_reason: None,
            cancelled_at: None,
            cancelled_by: None,
            created_at: String::new(),
            updated_at: String::new(),
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn reconstitute(
        id: Uuid,
        return_number: String,
        invoice_id: Uuid,
        customer_id: Uuid,
        return_type: String,
        reason: String,
        total: f64,
        created_by: Uuid,
        created_by_name: String,
        lines: Vec<ReturnLine>,
        created_at: String,
        updated_at: String,
        status: String,
        cancelled_reason: Option<String>,
        cancelled_at: Option<String>,
        cancelled_by: Option<Uuid>,
    ) -> Self {
        Self {
            id,
            return_number,
            invoice_id,
            customer_id,
            return_type,
            reason,
            total,
            created_by,
            created_by_name,
            lines,
            status,
            cancelled_reason,
            cancelled_at,
            cancelled_by,
            created_at,
            updated_at,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn return_number(&self) -> &str {
        &self.return_number
    }
    pub fn invoice_id(&self) -> Uuid {
        self.invoice_id
    }
    pub fn customer_id(&self) -> Uuid {
        self.customer_id
    }
    pub fn return_type(&self) -> &str {
        &self.return_type
    }
    pub fn reason(&self) -> &str {
        &self.reason
    }
    pub fn total(&self) -> f64 {
        self.total
    }
    pub fn created_by(&self) -> Uuid {
        self.created_by
    }
    pub fn created_by_name(&self) -> &str {
        &self.created_by_name
    }
    pub fn lines(&self) -> &[ReturnLine] {
        &self.lines
    }
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
    pub fn updated_at(&self) -> &str {
        &self.updated_at
    }
    pub fn status(&self) -> &str {
        &self.status
    }
    pub fn cancelled_reason(&self) -> Option<&str> {
        self.cancelled_reason.as_deref()
    }
    pub fn cancelled_at(&self) -> Option<&str> {
        self.cancelled_at.as_deref()
    }
    pub fn cancelled_by(&self) -> Option<Uuid> {
        self.cancelled_by
    }
    pub fn is_cancelled(&self) -> bool {
        self.status == "CANCELLED"
    }
}
