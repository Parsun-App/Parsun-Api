use laravel::db::{self, AssertSqlSafe};
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::shared::utils::current_timestamp;

#[derive(Debug, Clone)]
pub struct BalanceSnapshot {
    pub supplier_id: Uuid,
    pub total_balance: Decimal,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TransactionView {
    pub id: Uuid,
    pub type_value: String,
    pub amount: Decimal,
    pub reference_type: String,
    pub reference_id: Option<Uuid>,
    pub number: Option<String>,
    pub reference_number: Option<String>,
    pub created_by: Option<Uuid>,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TransactionPage {
    pub content: Vec<TransactionView>,
    pub total_elements: i64,
    pub size: i64,
    pub number: i64,
}

#[derive(Clone, Default)]
pub struct LocalSupplierBalanceGateway;

impl LocalSupplierBalanceGateway {
    pub fn new() -> Self {
        Self
    }

    pub async fn register_transaction(
        &self,
        supplier_id: Uuid,
        tx_type: &str,
        reference_type: &str,
        reference_id: Option<Uuid>,
        reference_number: Option<String>,
        delta: Decimal,
        created_by: Option<Uuid>,
    ) -> FinanceResult<BalanceSnapshot> {
        if delta == Decimal::from(0) {
            return Err(FinanceError::Validation(
                "El monto del movimiento debe ser distinto de cero".into(),
            ));
        }
        let connection = db::default_connection()?;
        let now = current_timestamp().await?;
        #[derive(Debug, db::FromRow)]
        struct BalanceRow {
            id: Uuid,
            total_balance: Decimal,
        }
        let existing: Option<BalanceRow> = connection
            .query(AssertSqlSafe(
                "SELECT id, total_balance FROM supplier_balances WHERE supplier_id = $1".to_string(),
            ))
            .bind(supplier_id)
            .select_one_as()
            .await?;
        let new_balance = existing
            .as_ref()
            .map(|row| row.total_balance.clone())
            .unwrap_or_else(|| Decimal::from(0))
            + delta.clone();
        if new_balance < Decimal::from(0) {
            return Err(FinanceError::Validation(
                "El monto excede el saldo a favor del proveedor".into(),
            ));
        }
        if let Some(row) = existing {
            connection
                .query(AssertSqlSafe(
                    "UPDATE supplier_balances SET total_balance = $2, updated_at = CAST($3 AS timestamp) WHERE id = $1"
                        .to_string(),
                ))
                .bind(row.id)
                .bind(new_balance.clone())
                .bind(now.clone())
                .update()
                .await?;
        } else {
            connection
                .query(AssertSqlSafe(
                    "INSERT INTO supplier_balances (id, supplier_id, total_balance, created_at, updated_at)
                     VALUES ($1, $2, $3, CAST($4 AS timestamp), CAST($4 AS timestamp))"
                        .to_string(),
                ))
                .bind(Uuid::new_v4())
                .bind(supplier_id)
                .bind(new_balance.clone())
                .bind(now.clone())
                .insert()
                .await?;
        }
        connection
            .query(AssertSqlSafe(
                "INSERT INTO supplier_balance_transactions (id, supplier_id, type, amount, reference_type,
                    reference_id, number, reference_number, created_by, created_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, CAST($10 AS timestamp))"
                    .to_string(),
            ))
            .bind(Uuid::new_v4())
            .bind(supplier_id)
            .bind(tx_type.to_owned())
            .bind(delta.abs())
            .bind(reference_type.to_owned())
            .bind(reference_id)
            .bind(reference_number.clone())
            .bind(reference_number)
            .bind(created_by)
            .bind(now)
            .insert()
            .await?;
        self.get_snapshot(supplier_id).await
    }

    pub async fn add_credit(
        &self,
        supplier_id: Uuid,
        amount: Decimal,
        reference_id: Uuid,
        reference_number: String,
        created_by: Option<Uuid>,
    ) -> FinanceResult<()> {
        if amount <= Decimal::from(0) {
            return Ok(());
        }
        self.register_transaction(
            supplier_id,
            "ADVANCED",
            "SUPPLIER_PAYMENT",
            Some(reference_id),
            Some(reference_number),
            amount,
            created_by,
        )
        .await?;
        Ok(())
    }

    pub async fn get_snapshot(&self, supplier_id: Uuid) -> FinanceResult<BalanceSnapshot> {
        #[derive(Debug, db::FromRow)]
        struct Row {
            supplier_id: Uuid,
            total_balance: Decimal,
            created_at: Option<String>,
            updated_at: Option<String>,
        }
        let row: Option<Row> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT supplier_id, total_balance,
                    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
                 FROM supplier_balances WHERE supplier_id = $1"
                    .to_string(),
            ))
            .bind(supplier_id)
            .select_one_as()
            .await?;
        Ok(row
            .map(|row| BalanceSnapshot {
                supplier_id: row.supplier_id,
                total_balance: row.total_balance,
                created_at: row.created_at,
                updated_at: row.updated_at,
            })
            .unwrap_or(BalanceSnapshot {
                supplier_id,
                total_balance: Decimal::from(0),
                created_at: None,
                updated_at: None,
            }))
    }

    pub async fn find_transactions(&self, supplier_id: Uuid, page: i64, size: i64) -> FinanceResult<TransactionPage> {
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            #[db(rename = "type")]
            tx_type: String,
            amount: Decimal,
            reference_type: String,
            reference_id: Option<Uuid>,
            number: Option<String>,
            reference_number: Option<String>,
            created_by: Option<Uuid>,
            created_at: Option<String>,
        }
        let connection = db::default_connection()?;
        let total: i64 = connection
            .query(AssertSqlSafe(
                "SELECT COUNT(*) FROM supplier_balance_transactions WHERE supplier_id = $1".to_string(),
            ))
            .bind(supplier_id)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let offset = page * size;
        let rows: Vec<Row> = connection
            .query(AssertSqlSafe(
                "SELECT id, type, amount, reference_type, reference_id, number, reference_number, created_by,
                    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at
                 FROM supplier_balance_transactions WHERE supplier_id = $1
                 ORDER BY created_at DESC LIMIT $2 OFFSET $3"
                    .to_string(),
            ))
            .bind(supplier_id)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        let content = rows
            .into_iter()
            .map(|row| TransactionView {
                id: row.id,
                type_value: row.tx_type,
                amount: row.amount,
                reference_type: row.reference_type,
                reference_id: row.reference_id,
                number: row.number,
                reference_number: row.reference_number,
                created_by: row.created_by,
                created_at: row.created_at,
            })
            .collect();
        Ok(TransactionPage {
            content,
            total_elements: total,
            size,
            number: page,
        })
    }
}
