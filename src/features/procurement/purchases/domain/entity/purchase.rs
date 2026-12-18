use super::purchase_return::PurchaseReturn;
use uuid::Uuid;

use crate::features::procurement::purchases::domain::entity::purchase_line::PurchaseLine;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::valueobjects::payment_type::PaymentType;
use crate::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;
use crate::features::procurement::purchases::domain::valueobjects::purchase_number::PurchaseNumber;
use crate::features::procurement::purchases::domain::valueobjects::purchase_status::PurchaseStatus;

#[derive(Debug, Clone)]
pub struct Purchase {
    id: PurchaseId,
    purchase_number: PurchaseNumber,
    supplier_id: Uuid,
    supplier_name: String,
    supplier_rif: String,
    created_by: Uuid,
    created_by_name: String,
    status: PurchaseStatus,
    payment_type: PaymentType,
    issue_date: String,
    due_date: String,
    returned_total: f64,
    return_status: Option<String>,
    notes: Option<String>,
    subtotal: f64,
    confirmed_at: Option<String>,
    cancelled_at: Option<String>,
    cancelled_reason: Option<String>,
    lines: Vec<PurchaseLine>,
    returns: Vec<PurchaseReturn>,
    created_at: String,
    updated_at: String,
}

impl Purchase {
    pub fn create(
        purchase_number: PurchaseNumber,
        supplier_id: Uuid,
        supplier_name: impl Into<String>,
        supplier_rif: impl Into<String>,
        created_by: Uuid,
        created_by_name: impl Into<String>,
        payment_type: PaymentType,
        notes: Option<String>,
        lines: Vec<PurchaseLine>,
        issue_date: Option<String>,
        due_date: Option<String>,
    ) -> Result<Self, PurchaseError> {
        if lines.is_empty() {
            return Err(PurchaseError::Validation("Purchase must have at least one line".into()));
        }
        let issue = issue_date.unwrap_or_else(today_string);
        let due = due_date.unwrap_or_else(|| add_days_to_date(&issue, 30));
        if due < issue {
            return Err(PurchaseError::Validation("Due date cannot be before issue date".into()));
        }
        let subtotal: f64 = lines.iter().map(PurchaseLine::line_total).sum();
        Ok(Self {
            id: PurchaseId::generate(),
            purchase_number,
            supplier_id,
            supplier_name: supplier_name.into(),
            supplier_rif: supplier_rif.into(),
            created_by,
            created_by_name: created_by_name.into(),
            status: PurchaseStatus::Draft,
            payment_type,
            issue_date: issue,
            due_date: due,
            returned_total: 0.0,
            return_status: None,
            notes,
            subtotal,
            confirmed_at: None,
            cancelled_at: None,
            cancelled_reason: None,
            lines,
            returns: Vec::new(),
            created_at: String::new(),
            updated_at: String::new(),
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn reconstitute(
        id: PurchaseId,
        purchase_number: PurchaseNumber,
        supplier_id: Uuid,
        supplier_name: String,
        supplier_rif: String,
        created_by: Uuid,
        created_by_name: String,
        status: PurchaseStatus,
        payment_type: PaymentType,
        issue_date: String,
        due_date: String,
        returned_total: f64,
        return_status: Option<String>,
        notes: Option<String>,
        subtotal: f64,
        confirmed_at: Option<String>,
        cancelled_at: Option<String>,
        cancelled_reason: Option<String>,
        lines: Vec<PurchaseLine>,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            purchase_number,
            supplier_id,
            supplier_name,
            supplier_rif,
            created_by,
            created_by_name,
            status,
            payment_type,
            issue_date,
            due_date,
            returned_total,
            return_status,
            notes,
            subtotal,
            confirmed_at,
            cancelled_at,
            cancelled_reason,
            lines,
            returns: Vec::new(),
            created_at,
            updated_at,
        }
    }

    pub fn update(&mut self, notes: Option<String>, lines: Vec<PurchaseLine>) -> Result<(), PurchaseError> {
        if self.status != PurchaseStatus::Draft {
            return Err(PurchaseError::InvalidState(
                "Only DRAFT purchases can be updated".into(),
            ));
        }
        if lines.is_empty() {
            return Err(PurchaseError::Validation("Purchase must have at least one line".into()));
        }
        self.notes = notes;
        self.subtotal = lines.iter().map(PurchaseLine::line_total).sum();
        self.lines = lines;
        Ok(())
    }

    pub fn update_payment_terms(
        &mut self,
        payment_type: PaymentType,
        issue_date: Option<String>,
        due_date: Option<String>,
    ) -> Result<(), PurchaseError> {
        if self.status != PurchaseStatus::Draft {
            return Err(PurchaseError::InvalidState(
                "Only DRAFT purchases can change payment terms".into(),
            ));
        }
        let issue = issue_date.unwrap_or_else(today_string);
        let due = due_date.unwrap_or_else(|| add_days_to_date(&issue, 30));
        if due < issue {
            return Err(PurchaseError::Validation("Due date cannot be before issue date".into()));
        }
        self.payment_type = payment_type;
        self.issue_date = issue;
        self.due_date = due;
        Ok(())
    }

    pub fn mark_manufacturing(&mut self) -> Result<(), PurchaseError> {
        if self.status != PurchaseStatus::Draft {
            return Err(PurchaseError::InvalidState(
                "Only DRAFT purchases can start manufacturing".into(),
            ));
        }
        self.status = PurchaseStatus::Manufacturing;
        Ok(())
    }

    pub fn mark_sent(&mut self) -> Result<(), PurchaseError> {
        if !matches!(self.status, PurchaseStatus::Draft | PurchaseStatus::Manufacturing) {
            return Err(PurchaseError::InvalidState(format!(
                "Only DRAFT or MANUFACTURING purchases can be sent, current: {}",
                self.status.as_str()
            )));
        }
        self.status = PurchaseStatus::Sent;
        Ok(())
    }

    pub fn start_receiving(&mut self) -> Result<(), PurchaseError> {
        if !matches!(
            self.status,
            PurchaseStatus::Draft | PurchaseStatus::Manufacturing | PurchaseStatus::Sent
        ) {
            return Err(PurchaseError::InvalidState(format!(
                "Only DRAFT, MANUFACTURING or SENT purchases can start receiving, current: {}",
                self.status.as_str()
            )));
        }
        self.status = PurchaseStatus::Receiving;
        Ok(())
    }

    pub fn confirm(&mut self) -> Result<(), PurchaseError> {
        if !matches!(
            self.status,
            PurchaseStatus::Draft | PurchaseStatus::Manufacturing | PurchaseStatus::Sent | PurchaseStatus::Receiving
        ) {
            return Err(PurchaseError::InvalidState(format!(
                "Only purchases pending reception can be confirmed, current: {}",
                self.status.as_str()
            )));
        }
        self.status = match self.payment_type {
            PaymentType::Cash => PurchaseStatus::Paid,
            PaymentType::Credit => PurchaseStatus::Confirmed,
        };
        self.confirmed_at = Some(String::new());
        Ok(())
    }

    pub fn register_return(&mut self, amount: f64) -> Result<(), PurchaseError> {
        if amount <= 0.0 {
            return Err(PurchaseError::Validation(
                "Return amount must be greater than zero".into(),
            ));
        }
        let new_returned = self.returned_total + amount;
        if new_returned > self.subtotal + 0.0001 {
            return Err(PurchaseError::Validation(
                "Returned total cannot exceed purchase subtotal".into(),
            ));
        }
        self.returned_total = new_returned;
        self.return_status = Some(if new_returned >= self.subtotal - 0.0001 {
            "FULLY_RETURNED".into()
        } else {
            "PARTIAL_RETURN".into()
        });
        Ok(())
    }

    pub fn remove_return(&mut self, amount: f64) -> Result<(), PurchaseError> {
        if amount <= 0.0 {
            return Err(PurchaseError::Validation(
                "Return amount must be greater than zero".into(),
            ));
        }
        let mut new_returned = self.returned_total - amount;
        if new_returned < 0.0 {
            new_returned = 0.0;
        }
        self.returned_total = new_returned;
        self.return_status = if new_returned.abs() < 0.0001 {
            None
        } else if new_returned >= self.subtotal - 0.0001 {
            Some("FULLY_RETURNED".into())
        } else {
            Some("PARTIAL_RETURN".into())
        };
        Ok(())
    }

    pub fn cancel(&mut self, reason: &str) -> Result<(), PurchaseError> {
        if !matches!(
            self.status,
            PurchaseStatus::Draft
                | PurchaseStatus::Manufacturing
                | PurchaseStatus::Sent
                | PurchaseStatus::Receiving
                | PurchaseStatus::Confirmed
                | PurchaseStatus::PartiallyPaid
        ) {
            return Err(PurchaseError::InvalidState(format!(
                "Purchase cannot be cancelled in status: {}",
                self.status.as_str()
            )));
        }
        if reason.trim().is_empty() {
            return Err(PurchaseError::Validation("Cancellation reason cannot be blank".into()));
        }
        self.status = PurchaseStatus::Cancelled;
        self.cancelled_at = Some(String::new());
        self.cancelled_reason = Some(reason.to_owned());
        Ok(())
    }

    pub fn delete(&self) -> Result<(), PurchaseError> {
        if self.status != PurchaseStatus::Draft {
            return Err(PurchaseError::InvalidState(
                "Only DRAFT purchases can be deleted".into(),
            ));
        }
        Ok(())
    }

    pub fn effective_status(&self) -> String {
        match self.return_status.as_deref() {
            Some("FULLY_RETURNED") => "CANCELLED".into(),
            Some(value) if !value.trim().is_empty() => value.to_owned(),
            _ => self.status.as_str().to_owned(),
        }
    }

    pub fn balance_total(&self) -> f64 {
        (self.subtotal - self.returned_total).max(0.0)
    }

    pub fn with_returns(mut self, returns: Vec<PurchaseReturn>) -> Self {
        self.returns = returns;
        self
    }

    pub fn returns(&self) -> &[PurchaseReturn] {
        &self.returns
    }

    pub fn id(&self) -> PurchaseId {
        self.id
    }
    pub fn purchase_number(&self) -> &PurchaseNumber {
        &self.purchase_number
    }
    pub fn supplier_id(&self) -> Uuid {
        self.supplier_id
    }
    pub fn supplier_name(&self) -> &str {
        &self.supplier_name
    }
    pub fn supplier_rif(&self) -> &str {
        &self.supplier_rif
    }
    pub fn created_by(&self) -> Uuid {
        self.created_by
    }
    pub fn created_by_name(&self) -> &str {
        &self.created_by_name
    }
    pub fn status(&self) -> PurchaseStatus {
        self.status
    }
    pub fn payment_type(&self) -> PaymentType {
        self.payment_type
    }
    pub fn issue_date(&self) -> &str {
        &self.issue_date
    }
    pub fn due_date(&self) -> &str {
        &self.due_date
    }
    pub fn returned_total(&self) -> f64 {
        self.returned_total
    }
    pub fn return_status(&self) -> Option<&str> {
        self.return_status.as_deref()
    }
    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }
    pub fn subtotal(&self) -> f64 {
        self.subtotal
    }
    pub fn confirmed_at(&self) -> Option<&str> {
        self.confirmed_at.as_deref()
    }
    pub fn cancelled_at(&self) -> Option<&str> {
        self.cancelled_at.as_deref()
    }
    pub fn cancelled_reason(&self) -> Option<&str> {
        self.cancelled_reason.as_deref()
    }
    pub fn lines(&self) -> &[PurchaseLine] {
        &self.lines
    }
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
    pub fn updated_at(&self) -> &str {
        &self.updated_at
    }
}

pub fn today_string() -> String {
    laravel::time::today().to_string()
}

pub fn add_days_to_date(date: &str, days: i64) -> String {
    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() != 3 {
        return date.to_owned();
    }
    let (Ok(y), Ok(m), Ok(d)) = (
        parts[0].parse::<i64>(),
        parts[1].parse::<i64>(),
        parts[2].parse::<i64>(),
    ) else {
        return date.to_owned();
    };
    let z = days_from_civil(y, m, d) + days;
    let (ny, nm, nd) = civil_from_days(z);
    format!("{ny:04}-{nm:02}-{nd:02}")
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = (if z >= 0 { z } else { z - 146096 }) / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}
