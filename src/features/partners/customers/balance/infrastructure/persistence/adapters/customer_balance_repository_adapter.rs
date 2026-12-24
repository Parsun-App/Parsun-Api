use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::partners::customers::balance::domain::entity::balance_transaction::BalanceTransaction;
use crate::features::partners::customers::balance::domain::entity::customer_balance::{BalanceError, CustomerBalance};
use crate::features::partners::customers::balance::domain::repository::customer_balance_repository::CustomerBalanceRepository;
use crate::features::partners::customers::balance::domain::valueobjects::balance_type::BalanceType;

#[derive(Debug, db::FromRow)]
struct BalanceRow {
    id: Uuid,
    customer_id: Uuid,
    total_balance: Decimal,
    created_at: Option<String>,
    updated_at: Option<String>,
}

impl BalanceRow {
    fn into_domain(self) -> CustomerBalance {
        CustomerBalance::reconstitute(
            self.id,
            self.customer_id,
            self.total_balance,
            self.created_at,
            self.updated_at,
        )
    }
}

#[derive(Debug, db::FromRow)]
struct TransactionRow {
    id: Uuid,
    customer_id: Uuid,
    kind: String,
    amount: Decimal,
    reference_type: String,
    reference_id: Option<Uuid>,
    number: Option<String>,
    reference_number: Option<String>,
    created_by: Uuid,
    created_at: Option<String>,
}

impl TransactionRow {
    fn into_domain(self) -> BalanceTransaction {
        BalanceTransaction::reconstitute(
            self.id,
            self.customer_id,
            BalanceType::from_db(&self.kind),
            self.amount,
            BalanceType::from_db(&self.reference_type),
            self.reference_id,
            self.number,
            self.reference_number,
            self.created_by,
            self.created_at,
        )
    }
}

#[derive(Clone, Default)]
pub struct CustomerBalanceRepositoryAdapter;

impl CustomerBalanceRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl CustomerBalanceRepository for CustomerBalanceRepositoryAdapter {
    async fn save(&self, balance: &CustomerBalance) -> Result<CustomerBalance, BalanceError> {
        let id = balance.id;
        let customer_id = balance.customer_id;
        let total_balance = balance.total_balance.clone();
        let exists: bool = db::query!("SELECT EXISTS(SELECT 1 FROM customer_balances WHERE id = {id})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        if exists {
            db::query!(
                "UPDATE customer_balances SET total_balance = {total_balance}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
            )
            .update()
            .await?;
        } else {
            db::query!(
                "INSERT INTO customer_balances (id, customer_id, total_balance, created_at, updated_at) \
                 VALUES ({id}, {customer_id}, {total_balance}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
            )
            .insert()
            .await?;
        }
        self.find_by_customer_id(customer_id)
            .await?
            .ok_or_else(|| BalanceError::Infrastructure("Unable to save customer balance".into()))
    }

    async fn find_by_customer_id(&self, customer_id: Uuid) -> Result<Option<CustomerBalance>, BalanceError> {
        let row: Option<BalanceRow> = db::query!(
            "SELECT id, customer_id, total_balance, \
                    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at, \
                    to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at \
             FROM customer_balances WHERE customer_id = {customer_id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(BalanceRow::into_domain))
    }

    async fn save_transaction(&self, transaction: &BalanceTransaction) -> Result<BalanceTransaction, BalanceError> {
        let id = transaction.id;
        let customer_id = transaction.customer_id;
        let kind = transaction.kind.as_str();
        let amount = transaction.amount.clone();
        let reference_type = transaction.reference_type.as_str();
        let reference_id = transaction.reference_id;
        let number = transaction.number.clone();
        let reference_number = transaction.reference_number.clone();
        let created_by = transaction.created_by;
        let row: Option<TransactionRow> = db::query!(
            "INSERT INTO balance_transactions (id, customer_id, type, amount, reference_type, \
             reference_id, number, reference_number, created_by, created_at) \
             VALUES ({id}, {customer_id}, {kind}, {amount}, {reference_type}, {reference_id}, \
             {number}, {reference_number}, {created_by}, CURRENT_TIMESTAMP) \
             RETURNING id, customer_id, type AS kind, amount, reference_type, reference_id, number, \
             reference_number, created_by, to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at"
        )
        .insert_returning_as()
        .await?;
        row.map(TransactionRow::into_domain)
            .ok_or_else(|| BalanceError::Infrastructure("Unable to save balance transaction".into()))
    }

    async fn find_transactions_by_customer_id(
        &self,
        customer_id: Uuid,
        page: i64,
        size: i64,
    ) -> Result<(Vec<BalanceTransaction>, i64), BalanceError> {
        self.find_transactions_by_customer_id_filtered(customer_id, page, size, &[])
            .await
    }

    async fn find_transactions_by_customer_id_filtered(
        &self,
        customer_id: Uuid,
        page: i64,
        size: i64,
        kinds: &[String],
    ) -> Result<(Vec<BalanceTransaction>, i64), BalanceError> {
        let kinds_filter = kinds
            .iter()
            .map(|kind| kind.trim().to_uppercase())
            .filter(|kind| !kind.is_empty())
            .collect::<Vec<_>>();
        let kinds_value = (!kinds_filter.is_empty()).then(|| kinds_filter.join(","));
        let total: i64 = db::query!(
            "SELECT COUNT(*) FROM balance_transactions
             WHERE customer_id = {customer_id}
               AND ({kinds_value}::text IS NULL OR (
                   type = ANY(string_to_array({kinds_value}::text, ','))
                   OR ('CREDITS' = ANY(string_to_array({kinds_value}::text, ',')) AND amount > 0)
                   OR ('USES' = ANY(string_to_array({kinds_value}::text, ',')) AND amount < 0)
               ))"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
        let offset = page * size;
        let rows: Vec<TransactionRow> = db::query!(
            "SELECT id, customer_id, type AS kind, amount, reference_type, reference_id, number, \
                    reference_number, created_by, \
                    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at \
             FROM balance_transactions
             WHERE customer_id = {customer_id}
               AND ({kinds_value}::text IS NULL OR (
                   type = ANY(string_to_array({kinds_value}::text, ','))
                   OR ('CREDITS' = ANY(string_to_array({kinds_value}::text, ',')) AND amount > 0)
                   OR ('USES' = ANY(string_to_array({kinds_value}::text, ',')) AND amount < 0)
               ))
             ORDER BY created_at DESC LIMIT {size} OFFSET {offset}"
        )
        .select_as()
        .await?;
        Ok((rows.into_iter().map(TransactionRow::into_domain).collect(), total))
    }
}
