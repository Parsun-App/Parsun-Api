use laravel::db::{self, AssertSqlSafe};
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::payments::collection::domain::entity::payment_target::PaymentTarget;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

#[derive(Clone, Default)]
pub struct PaymentTargetRepositoryAdapter;

impl PaymentTargetRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }

    pub async fn insert_many(&self, targets: &[PaymentTarget]) -> FinanceResult<()> {
        if targets.is_empty() {
            return Ok(());
        }
        const COLUMNS: usize = 5;
        let mut sql = String::from(
            "INSERT INTO payment_targets (id, payment_id, invoice_id, amount, created_at) VALUES ",
        );
        for index in 0..targets.len() {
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
        for target in targets {
            query = query
                .bind(target.id)
                .bind(target.payment_id)
                .bind(target.invoice_id)
                .bind(target.amount.clone())
                .bind(target.created_at.clone());
        }
        query.insert().await?;
        Ok(())
    }

    pub async fn find_by_payment_id(&self, payment_id: Uuid) -> FinanceResult<Vec<PaymentTarget>> {
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            payment_id: Uuid,
            invoice_id: Uuid,
            amount: Decimal,
            created_at: String,
        }
        let rows: Vec<Row> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT id, payment_id, invoice_id, amount,
                    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at
                 FROM payment_targets WHERE payment_id = $1
                 ORDER BY created_at ASC, id ASC"
                    .to_string(),
            ))
            .bind(payment_id)
            .select_as()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| PaymentTarget {
                id: row.id,
                payment_id: row.payment_id,
                invoice_id: row.invoice_id,
                amount: row.amount,
                created_at: row.created_at,
            })
            .collect())
    }
}
