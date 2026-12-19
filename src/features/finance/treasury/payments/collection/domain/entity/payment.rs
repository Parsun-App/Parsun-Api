use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_source::PaymentSource;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_status::PaymentStatus;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

#[derive(Debug, Clone)]
pub struct Payment {
    pub id: Uuid,
    pub payment_number: String,
    pub customer_id: Uuid,
    pub amount: Decimal,
    pub balance_amount: Decimal,
    pub payment_method_id: Option<Uuid>,
    pub source: PaymentSource,
    pub reference_number: Option<String>,
    pub payment_date: String,
    pub notes: Option<String>,
    pub status: PaymentStatus,
    pub applied_amount: Decimal,
    pub created_by: Option<Uuid>,
    pub created_by_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub cancelled_reason: Option<String>,
    pub verified_by: Option<Uuid>,
    pub verified_by_name: Option<String>,
    pub verified_at: Option<String>,
    pub target_invoice_id: Option<Uuid>,
    pub voucher_path: Option<String>,
}

impl Payment {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        payment_number: String,
        customer_id: Uuid,
        amount: Decimal,
        balance_amount: Decimal,
        payment_method_id: Option<Uuid>,
        source: PaymentSource,
        reference_number: Option<String>,
        payment_date: String,
        notes: Option<String>,
        created_by: Option<Uuid>,
        created_by_name: Option<String>,
        status: PaymentStatus,
        target_invoice_id: Option<Uuid>,
        voucher_path: Option<String>,
        now: String,
    ) -> FinanceResult<Self> {
        if amount <= Decimal::from(0) {
            return Err(FinanceError::Validation("Amount must be greater than zero".into()));
        }
        if balance_amount < Decimal::from(0) || balance_amount > amount {
            return Err(FinanceError::Validation(
                "Balance amount must be between zero and the payment amount".into(),
            ));
        }
        if source == PaymentSource::PaymentMethod && payment_method_id.is_none() {
            return Err(FinanceError::Validation(
                "Payment method cannot be null when source is PAYMENT_METHOD".into(),
            ));
        }
        if target_invoice_id.is_none() {
            return Err(FinanceError::Validation(
                "Target invoice is required for every payment".into(),
            ));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            payment_number,
            customer_id,
            amount,
            balance_amount,
            payment_method_id,
            source,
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
            target_invoice_id,
            voucher_path,
        })
    }

    pub fn apply(&mut self, amount: Decimal, now: String) -> FinanceResult<()> {
        if self.status == PaymentStatus::Cancelled {
            return Err(FinanceError::Conflict("Cannot apply to a cancelled payment".into()));
        }
        if amount <= Decimal::from(0) {
            return Err(FinanceError::Validation("Amount must be greater than zero".into()));
        }
        let new_applied = self.applied_amount.clone() + amount;
        if new_applied > self.amount {
            return Err(FinanceError::Validation(
                "Applied amount cannot exceed payment total".into(),
            ));
        }
        self.applied_amount = new_applied;
        self.status = PaymentStatus::Applied;
        self.updated_at = now;
        Ok(())
    }

    pub fn approve(&mut self, reason: &str, user_id: Uuid, user_name: &str, now: String) -> FinanceResult<()> {
        if self.status != PaymentStatus::Pending {
            return Err(FinanceError::Conflict(format!(
                "Only PENDING payments can be approved, current: {}",
                self.status.as_str()
            )));
        }
        if reason.trim().is_empty() {
            return Err(FinanceError::Validation("Approval reason cannot be blank".into()));
        }
        self.status = PaymentStatus::Applied;
        self.verified_by = Some(user_id);
        self.verified_by_name = Some(user_name.to_owned());
        self.verified_at = Some(now.clone());
        self.updated_at = now;
        Ok(())
    }

    pub fn reject(&mut self, reason: &str, user_id: Uuid, user_name: &str, now: String) -> FinanceResult<()> {
        if self.status != PaymentStatus::Pending {
            return Err(FinanceError::Conflict(format!(
                "Only PENDING payments can be rejected, current: {}",
                self.status.as_str()
            )));
        }
        if reason.trim().is_empty() {
            return Err(FinanceError::Validation("Rejection reason cannot be blank".into()));
        }
        self.status = PaymentStatus::Rejected;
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
        customer_id: Uuid,
        amount: Decimal,
        balance_amount: Decimal,
        payment_method_id: Option<Uuid>,
        source: PaymentSource,
        reference_number: Option<String>,
        payment_date: String,
        notes: Option<String>,
        status: PaymentStatus,
        applied_amount: Decimal,
        created_by: Option<Uuid>,
        created_by_name: Option<String>,
        created_at: String,
        updated_at: String,
        cancelled_reason: Option<String>,
        verified_by: Option<Uuid>,
        verified_by_name: Option<String>,
        verified_at: Option<String>,
        target_invoice_id: Option<Uuid>,
        voucher_path: Option<String>,
    ) -> Self {
        Self {
            id,
            payment_number,
            customer_id,
            amount,
            balance_amount,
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
            target_invoice_id,
            voucher_path,
        }
    }

    pub fn with_updated_details(
        &self,
        reference_number: Option<String>,
        payment_date: String,
        payment_method_id: Option<Uuid>,
        notes: Option<String>,
        now: String,
        verified_at: Option<String>,
    ) -> Self {
        let mut cloned = self.clone();
        cloned.reference_number = reference_number;
        cloned.payment_date = payment_date;
        cloned.payment_method_id = payment_method_id;
        cloned.notes = notes;
        cloned.updated_at = now;
        cloned.verified_at = verified_at;
        cloned
    }
}
