use laravel::db::{self, AssertSqlSafe};
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::payments::payable::application::ports::out::payable_purchase_gateway::PayablePurchase;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

#[derive(Clone, Default)]
pub struct LocalPayablePurchaseGateway;

impl LocalPayablePurchaseGateway {
    pub fn new() -> Self {
        Self
    }

    pub async fn find_payable_by_supplier(&self, supplier_id: Uuid) -> FinanceResult<Vec<PayablePurchase>> {
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            supplier_id: Uuid,
            subtotal: Decimal,
            returned_total: Option<Decimal>,
        }
        let rows: Vec<Row> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT id, supplier_id, subtotal, returned_total FROM purchases
                 WHERE supplier_id = $1 AND status IN ('CONFIRMED', 'PARTIALLY_PAID')
                 ORDER BY created_at ASC"
                    .to_string(),
            ))
            .bind(supplier_id)
            .select_as()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| PayablePurchase {
                id: row.id,
                supplier_id: row.supplier_id,
                subtotal: row.subtotal,
                returned_total: row.returned_total,
            })
            .collect())
    }

    pub async fn find_by_id(&self, purchase_id: Uuid) -> FinanceResult<Option<PayablePurchase>> {
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            supplier_id: Uuid,
            subtotal: Decimal,
            returned_total: Option<Decimal>,
        }
        let row: Option<Row> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT id, supplier_id, subtotal, returned_total FROM purchases WHERE id = $1".to_string(),
            ))
            .bind(purchase_id)
            .select_one_as()
            .await?;
        Ok(row.map(|row| PayablePurchase {
            id: row.id,
            supplier_id: row.supplier_id,
            subtotal: row.subtotal,
            returned_total: row.returned_total,
        }))
    }

    pub async fn apply_paid_total(&self, purchase_id: Uuid, total_paid: Decimal) -> FinanceResult<()> {
        if total_paid <= Decimal::from(0) {
            return Ok(());
        }
        let purchase = self
            .find_by_id(purchase_id)
            .await?
            .ok_or_else(|| FinanceError::Validation(format!("Purchase not found: {purchase_id}")))?;
        let total = purchase.balance_total();
        let status = if total_paid >= total { "PAID" } else { "PARTIALLY_PAID" };
        db::default_connection()?
            .query(AssertSqlSafe(
                "UPDATE purchases SET status = $2, updated_at = CURRENT_TIMESTAMP WHERE id = $1".to_string(),
            ))
            .bind(purchase_id)
            .bind(status.to_owned())
            .update()
            .await?;
        Ok(())
    }
}
