use uuid::Uuid;

use crate::features::procurement::purchases::domain::entity::purchase_return_line::PurchaseReturnLine;
use crate::features::procurement::purchases::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;
use crate::features::procurement::purchases::domain::valueobjects::purchase_return_id::PurchaseReturnId;
use crate::features::procurement::purchases::domain::valueobjects::purchase_return_number::PurchaseReturnNumber;
use crate::features::procurement::purchases::domain::valueobjects::purchase_return_type::PurchaseReturnType;

#[derive(Debug, Clone)]
pub struct PurchaseReturn {
    id: PurchaseReturnId,
    return_number: PurchaseReturnNumber,
    purchase_id: Uuid,
    supplier_id: Uuid,
    return_type: PurchaseReturnType,
    reason: String,
    total: f64,
    lines: Vec<PurchaseReturnLine>,
    created_by: Uuid,
    created_by_name: String,
    status: String,
    cancelled_reason: Option<String>,
    cancelled_at: Option<String>,
    cancelled_by: Option<Uuid>,
    created_at: String,
    updated_at: String,
}

impl PurchaseReturn {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        return_number: PurchaseReturnNumber,
        purchase_id: Uuid,
        supplier_id: Uuid,
        return_type: PurchaseReturnType,
        reason: String,
        total: f64,
        lines: Vec<PurchaseReturnLine>,
        created_by: Uuid,
        created_by_name: String,
    ) -> Result<Self, PurchaseReturnError> {
        if reason.trim().is_empty() {
            return Err(PurchaseReturnError::Validation("Reason cannot be blank".into()));
        }
        if lines.is_empty() {
            return Err(PurchaseReturnError::Validation(
                "Return must have at least one line".into(),
            ));
        }
        let calculated_total: f64 = lines.iter().map(PurchaseReturnLine::subtotal).sum();
        if (calculated_total - total).abs() > 0.0001 {
            return Err(PurchaseReturnError::Validation(
                "Total does not match sum of line subtotals".into(),
            ));
        }
        Ok(Self {
            id: PurchaseReturnId::generate(),
            return_number,
            purchase_id,
            supplier_id,
            return_type,
            reason,
            total,
            lines,
            created_by,
            created_by_name,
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
        id: PurchaseReturnId,
        return_number: PurchaseReturnNumber,
        purchase_id: Uuid,
        supplier_id: Uuid,
        return_type: PurchaseReturnType,
        reason: String,
        total: f64,
        lines: Vec<PurchaseReturnLine>,
        created_by: Uuid,
        created_by_name: String,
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
            purchase_id,
            supplier_id,
            return_type,
            reason,
            total,
            lines,
            created_by,
            created_by_name,
            status,
            cancelled_reason,
            cancelled_at,
            cancelled_by,
            created_at,
            updated_at,
        }
    }

    pub fn id(&self) -> PurchaseReturnId {
        self.id
    }
    pub fn return_number(&self) -> &PurchaseReturnNumber {
        &self.return_number
    }
    pub fn purchase_id(&self) -> Uuid {
        self.purchase_id
    }
    pub fn supplier_id(&self) -> Uuid {
        self.supplier_id
    }
    pub fn return_type(&self) -> PurchaseReturnType {
        self.return_type
    }
    pub fn reason(&self) -> &str {
        &self.reason
    }
    pub fn total(&self) -> f64 {
        self.total
    }
    pub fn lines(&self) -> &[PurchaseReturnLine] {
        &self.lines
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
