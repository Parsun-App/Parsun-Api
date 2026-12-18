use laravel::db::{self, AssertSqlSafe};
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::payments::collection::domain::entity::payment_allocation::PaymentAllocation;
use crate::features::finance::treasury::shared::error::FinanceResult;

#[derive(Clone, Default)]
pub struct PaymentAllocationRepositoryAdapter;

impl PaymentAllocationRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }

    pub async fn save(&self, allocation: &PaymentAllocation) -> FinanceResult<()> {
        db::default_connection()?
            .query(AssertSqlSafe(
                "INSERT INTO payment_allocations (id, payment_id, invoice_id, allocated_amount, created_at)
                 VALUES ($1, $2, $3, $4, CAST($5 AS timestamp))"
                    .to_string(),
            ))
            .bind(allocation.id)
            .bind(allocation.payment_id)
            .bind(allocation.invoice_id)
            .bind(allocation.allocated_amount.clone())
            .bind(allocation.created_at.clone())
            .insert()
            .await?;
        Ok(())
    }

    pub async fn sum_by_invoice_ids(&self, invoice_ids: &[Uuid]) -> FinanceResult<Vec<(Uuid, Decimal)>> {
        let mut result = Vec::new();
        for invoice_id in invoice_ids {
            let sum: Option<Decimal> = db::default_connection()?
                .query(AssertSqlSafe(
                    "SELECT COALESCE(SUM(a.allocated_amount), 0) FROM payment_allocations a
                     JOIN payments p ON p.id = a.payment_id
                     WHERE a.invoice_id = $1 AND p.status <> 'CANCELLED'"
                        .to_string(),
                ))
                .bind(*invoice_id)
                .scalar::<Decimal>()
                .await?;
            result.push((*invoice_id, sum.unwrap_or_else(|| Decimal::from(0))));
        }
        Ok(result)
    }

    pub async fn allocated_amount_by_invoice_id(&self, invoice_id: Uuid) -> FinanceResult<Decimal> {
        let sum: Option<Decimal> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT COALESCE(SUM(allocated_amount), 0) FROM payment_allocations WHERE invoice_id = $1".to_string(),
            ))
            .bind(invoice_id)
            .scalar::<Decimal>()
            .await?;
        Ok(sum.unwrap_or_else(|| Decimal::from(0)))
    }
}
