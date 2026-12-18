use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::payments::payable::domain::valueobjects::supplier_payment_source::SupplierPaymentSource;
use crate::features::finance::treasury::payments::payable::domain::valueobjects::supplier_payment_status::SupplierPaymentStatus;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

#[derive(Debug, Clone)]
pub struct SupplierPayment {
    pub id: Uuid,
    pub payment_number: String,
    pub supplier_id: Uuid,
    pub amount: Decimal,
    pub payment_method_id: Option<Uuid>,
    pub source: SupplierPaymentSource,
    pub reference_number: Option<String>,
    pub payment_date: String,
    pub notes: Option<String>,
    pub status: SupplierPaymentStatus,
    pub applied_amount: Decimal,
    pub created_by: Option<Uuid>,
    pub created_by_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub cancelled_reason: Option<String>,
    pub verified_by: Option<Uuid>,
    pub verified_by_name: Option<String>,
    pub verified_at: Option<String>,
    pub voucher_path: Option<String>,
}

impl SupplierPayment {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        payment_number: String,
        supplier_id: Uuid,
        amount: Decimal,
        payment_method_id: Option<Uuid>,
        reference_number: Option<String>,
        payment_date: String,
        notes: Option<String>,
        created_by: Option<Uuid>,
        created_by_name: Option<String>,
        status: SupplierPaymentStatus,
        voucher_path: Option<String>,
        now: String,
    ) -> FinanceResult<Self> {
        if amount <= Decimal::from(0) {
            return Err(FinanceError::Validation("Amount must be greater than zero".into()));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            payment_number,
            supplier_id,
            amount,
            payment_method_id,
            source: SupplierPaymentSource::PaymentMethod,
            reference_number,
            payment_date,
            notes,
            status,
            applied_amount: Decimal::from(0),
            created_by,
            created_by_name,
            created_at: now.clone(),
            updated_at: now,
            cancelled_reason: None,
            verified_by: None,
            verified_by_name: None,
            verified_at: None,
            voucher_path,
        })
    }

    pub fn apply(&mut self, amount_to_apply: Decimal, now: String) -> FinanceResult<()> {
        if self.status == SupplierPaymentStatus::Cancelled {
            return Err(FinanceError::Conflict("Cannot apply to a cancelled payment".into()));
        }
        if amount_to_apply <= Decimal::from(0) {
            return Err(FinanceError::Validation("Amount must be greater than zero".into()));
        }
        let new_applied = self.applied_amount.clone() + amount_to_apply;
        if new_applied > self.amount {
            return Err(FinanceError::Validation(
                "Applied amount cannot exceed payment total".into(),
            ));
        }
        self.applied_amount = new_applied;
        self.status = SupplierPaymentStatus::Applied;
        self.updated_at = now;
        Ok(())
    }

    pub fn approve(&mut self, reason: &str, user_id: Uuid, user_name: &str, now: String) -> FinanceResult<()> {
        if self.status != SupplierPaymentStatus::Pending {
            return Err(FinanceError::Conflict(format!(
                "Only PENDING payments can be approved, current: {}",
                self.status.as_str()
            )));
        }
        if reason.trim().is_empty() {
            return Err(FinanceError::Validation("Approval reason cannot be blank".into()));
        }
        self.status = SupplierPaymentStatus::Applied;
        self.verified_by = Some(user_id);
        self.verified_by_name = Some(user_name.to_owned());
        self.verified_at = Some(now.clone());
        self.updated_at = now;
        Ok(())
    }

    pub fn reject(&mut self, reason: &str, user_id: Uuid, user_name: &str, now: String) -> FinanceResult<()> {
        if self.status != SupplierPaymentStatus::Pending {
            return Err(FinanceError::Conflict(format!(
                "Only PENDING payments can be rejected, current: {}",
                self.status.as_str()
            )));
        }
        if reason.trim().is_empty() {
            return Err(FinanceError::Validation("Rejection reason cannot be blank".into()));
        }
        self.status = SupplierPaymentStatus::Rejected;
        self.cancelled_reason = Some(reason.to_owned());
        self.verified_by = Some(user_id);
        self.verified_by_name = Some(user_name.to_owned());
        self.verified_at = Some(now.clone());
        self.updated_at = now;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn reconstitute(
        id: Uuid,
        payment_number: String,
        supplier_id: Uuid,
        amount: Decimal,
        payment_method_id: Option<Uuid>,
        source: SupplierPaymentSource,
        reference_number: Option<String>,
        payment_date: String,
        notes: Option<String>,
        status: SupplierPaymentStatus,
        applied_amount: Decimal,
        created_by: Option<Uuid>,
        created_by_name: Option<String>,
        created_at: String,
        updated_at: String,
        cancelled_reason: Option<String>,
        verified_by: Option<Uuid>,
        verified_by_name: Option<String>,
        verified_at: Option<String>,
        voucher_path: Option<String>,
    ) -> Self {
        Self {
            id,
            payment_number,
            supplier_id,
            amount,
            payment_method_id,
            source,
            reference_number,
            payment_date,
            notes,
            status,
            applied_amount,
            created_by,
            created_by_name,
            created_at,
            updated_at,
            cancelled_reason,
            verified_by,
            verified_by_name,
            verified_at,
            voucher_path,
        }
    }
}
