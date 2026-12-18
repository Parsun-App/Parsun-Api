use laravel::db::{self, AssertSqlSafe};
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::payments::payable::domain::entity::supplier_payment_allocation::SupplierPaymentAllocation;
use crate::features::finance::treasury::shared::error::FinanceResult;

#[derive(Clone, Default)]
pub struct SupplierPaymentAllocationRepositoryAdapter;

impl SupplierPaymentAllocationRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }

    pub async fn save(&self, allocation: &SupplierPaymentAllocation) -> FinanceResult<()> {
        db::default_connection()?
            .query(AssertSqlSafe(
                "INSERT INTO supplier_payment_allocations (id, payment_id, purchase_id, allocated_amount, created_at)
                 VALUES ($1, $2, $3, $4, CAST($5 AS timestamp))"
                    .to_string(),
            ))
            .bind(allocation.id)
            .bind(allocation.payment_id)
            .bind(allocation.purchase_id)
            .bind(allocation.allocated_amount.clone())
            .bind(allocation.created_at.clone())
            .insert()
            .await?;
        Ok(())
    }

    pub async fn allocated_amount_by_purchase_id(&self, purchase_id: Uuid) -> FinanceResult<Decimal> {
        let sum: Option<Decimal> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT COALESCE(SUM(allocated_amount), 0) FROM supplier_payment_allocations WHERE purchase_id = $1"
                    .to_string(),
            ))
            .bind(purchase_id)
            .scalar::<Decimal>()
            .await?;
        Ok(sum.unwrap_or_else(|| Decimal::from(0)))
    }
}
