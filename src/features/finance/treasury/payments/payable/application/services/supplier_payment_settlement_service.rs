use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::payable::domain::entity::supplier_payment::SupplierPayment;
use crate::features::finance::treasury::payments::payable::domain::entity::supplier_payment_allocation::SupplierPaymentAllocation;
use crate::features::finance::treasury::payments::payable::infrastructure::integration::local_payable_purchase_gateway::LocalPayablePurchaseGateway;
use crate::features::finance::treasury::payments::payable::infrastructure::integration::local_supplier_balance_gateway::LocalSupplierBalanceGateway;
use crate::features::finance::treasury::payments::payable::infrastructure::persistence::adapters::supplier_payment_allocation_repository_adapter::SupplierPaymentAllocationRepositoryAdapter;
use crate::features::finance::treasury::payments::payable::infrastructure::persistence::adapters::supplier_payment_repository_adapter::SupplierPaymentRepositoryAdapter;
use crate::features::finance::treasury::shared::utils::current_timestamp;

pub struct SupplierPaymentSettlementService;

impl SupplierPaymentSettlementService {
    pub fn new() -> Self {
        Self
    }

    pub async fn settle(&self, mut payment: SupplierPayment, actor_id: Option<Uuid>) -> FinanceResult<SupplierPayment> {
        let purchases = LocalPayablePurchaseGateway::new();
        let allocations = SupplierPaymentAllocationRepositoryAdapter::new();
        let balances = LocalSupplierBalanceGateway::new();
        let payments = SupplierPaymentRepositoryAdapter::new();
        let mut remaining = payment.amount.clone();
        let payable = purchases.find_payable_by_supplier(payment.supplier_id).await?;
        for purchase in payable {
            if remaining <= Decimal::from(0) {
                break;
            }
            let already_paid = allocations.allocated_amount_by_purchase_id(purchase.id).await?;
            let balance = purchase.balance_total() - already_paid.clone();
            if balance <= Decimal::from(0) {
                continue;
            }
            let to_apply = if remaining < balance {
                remaining.clone()
            } else {
                balance
            };
            let now = current_timestamp().await?;
            let allocation = SupplierPaymentAllocation::create(payment.id, purchase.id, to_apply.clone(), now)?;
            allocations.save(&allocation).await?;
            purchases
                .apply_paid_total(purchase.id, already_paid + to_apply.clone())
                .await?;
            remaining = remaining - to_apply;
        }
        if remaining > Decimal::from(0) {
            balances
                .add_credit(
                    payment.supplier_id,
                    remaining.clone(),
                    payment.id,
                    payment.payment_number.clone(),
                    actor_id,
                )
                .await?;
        }
        let applied = payment.amount.clone() - remaining;
        if applied > Decimal::from(0) {
            let now = current_timestamp().await?;
            payment.apply(applied, now)?;
        }
        payments.save(&payment).await
    }

    pub async fn settle_purchase(
        &self,
        mut payment: SupplierPayment,
        purchase_id: Uuid,
        amount: Decimal,
        actor_id: Option<Uuid>,
    ) -> FinanceResult<SupplierPayment> {
        let purchases = LocalPayablePurchaseGateway::new();
        let allocations = SupplierPaymentAllocationRepositoryAdapter::new();
        let balances = LocalSupplierBalanceGateway::new();
        let payments = SupplierPaymentRepositoryAdapter::new();
        let purchase = purchases
            .find_by_id(purchase_id)
            .await?
            .ok_or_else(|| FinanceError::Validation(format!("Purchase not found: {purchase_id}")))?;
        let already_paid = allocations.allocated_amount_by_purchase_id(purchase_id).await?;
        let balance = purchase.balance_total() - already_paid.clone();
        if amount > balance {
            return Err(FinanceError::Validation(format!(
                "Amount exceeds purchase balance: {}",
                balance
            )));
        }
        let now = current_timestamp().await?;
        let allocation = SupplierPaymentAllocation::create(payment.id, purchase_id, amount.clone(), now)?;
        allocations.save(&allocation).await?;
        purchases
            .apply_paid_total(purchase_id, already_paid + amount.clone())
            .await?;
        let remaining = payment.amount.clone() - amount.clone();
        if remaining > Decimal::from(0) {
            balances
                .add_credit(
                    payment.supplier_id,
                    remaining,
                    payment.id,
                    payment.payment_number.clone(),
                    actor_id,
                )
                .await?;
        }
        let now = current_timestamp().await?;
        payment.apply(amount, now)?;
        payments.save(&payment).await
    }
}
