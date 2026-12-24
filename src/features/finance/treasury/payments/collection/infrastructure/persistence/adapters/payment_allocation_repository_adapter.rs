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

    pub async fn insert_many(&self, allocations: &[PaymentAllocation]) -> FinanceResult<()> {
        if allocations.is_empty() {
            return Ok(());
        }
        const COLUMNS: usize = 5;
        let mut sql = String::from(
            "INSERT INTO payment_allocations (id, payment_id, invoice_id, allocated_amount, created_at) VALUES ",
        );
        for index in 0..allocations.len() {
            if index > 0 {
                sql.push_str(", ");
            }
            let base = index * COLUMNS + 1;
            sql.push_str(&format!(
                "(${0}, ${1}, ${2}, ${3}, CAST(${4} AS timestamp))",
                base,
                base + 1,
                base + 2,
                base + 3,
                base + 4,
            ));
        }
        let mut query = db::default_connection()?.query(AssertSqlSafe(sql));
        for allocation in allocations {
            query = query
                .bind(allocation.id)
                .bind(allocation.payment_id)
                .bind(allocation.invoice_id)
                .bind(allocation.allocated_amount.clone())
                .bind(allocation.created_at.clone());
        }
        query.insert().await?;
        Ok(())
    }

    pub async fn sum_by_invoice_ids(&self, invoice_ids: &[Uuid]) -> FinanceResult<Vec<(Uuid, Decimal)>> {
        if invoice_ids.is_empty() {
            return Ok(Vec::new());
        }
        let ids = invoice_ids.to_vec();
        #[derive(Debug, db::FromRow)]
        struct Row {
            invoice_id: Uuid,
            total: Decimal,
        }
        let rows: Vec<Row> = db::query!(
            "SELECT a.invoice_id, COALESCE(SUM(a.allocated_amount), 0) AS total
             FROM payment_allocations a
             JOIN payments p ON p.id = a.payment_id
             WHERE a.invoice_id IN ({...ids}) AND p.status NOT IN ('CANCELLED', 'REJECTED')
             GROUP BY a.invoice_id"
        )
        .select_as()
        .await?;
        Ok(rows.into_iter().map(|row| (row.invoice_id, row.total)).collect())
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
