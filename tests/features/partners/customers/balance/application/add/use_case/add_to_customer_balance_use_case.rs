use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::features::partners::customers::balance::application::add::use_case::add_to_customer_balance_use_case::AddToCustomerBalanceUseCase;
use app::features::partners::customers::balance::domain::entity::balance_transaction::BalanceTransaction;
use app::features::partners::customers::balance::domain::entity::customer_balance::{BalanceError, CustomerBalance};
use app::features::partners::customers::balance::domain::repository::customer_balance_repository::CustomerBalanceRepository;
use app::features::partners::customers::balance::domain::valueobjects::balance_type::BalanceType;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Default, Clone)]
struct FakeBalances {
    balances: Arc<Mutex<HashMap<Uuid, CustomerBalance>>>,
    transactions: Arc<Mutex<Vec<BalanceTransaction>>>,
}

impl FakeBalances {
    fn transactions(&self) -> Vec<BalanceTransaction> {
        self.transactions.lock().expect("lock").clone()
    }
}

impl CustomerBalanceRepository for FakeBalances {
    async fn save(&self, balance: &CustomerBalance) -> Result<CustomerBalance, BalanceError> {
        self.balances
            .lock()
            .expect("lock")
            .insert(balance.customer_id, balance.clone());
        Ok(balance.clone())
    }
    async fn find_by_customer_id(&self, customer_id: Uuid) -> Result<Option<CustomerBalance>, BalanceError> {
        Ok(self.balances.lock().expect("lock").get(&customer_id).cloned())
    }
    async fn save_transaction(&self, transaction: &BalanceTransaction) -> Result<BalanceTransaction, BalanceError> {
        self.transactions.lock().expect("lock").push(transaction.clone());
        Ok(transaction.clone())
    }
    async fn find_transactions_by_customer_id(
        &self,
        _customer_id: Uuid,
        _page: i64,
        _size: i64,
    ) -> Result<(Vec<BalanceTransaction>, i64), BalanceError> {
        Ok((Vec::new(), 0))
    }
}

#[tokio::test]
async fn creates_balance_and_records_transaction() {
    let repo = FakeBalances::default();
    let use_case = AddToCustomerBalanceUseCase::new(repo.clone());
    let customer_id = Uuid::new_v4();
    let created_by = Uuid::new_v4();

    let response = use_case
        .execute(
            customer_id,
            BalanceType::Payments,
            Decimal::from(75i64),
            BalanceType::Payments,
            None,
            Some("PAY-1".into()),
            None,
            created_by,
        )
        .await
        .expect("added");
    assert_eq!(response.total_balance, serde_json::json!(75));
    let txs = repo.transactions();
    assert_eq!(txs.len(), 1);
    assert_eq!(txs[0].amount, Decimal::from(75i64));
    assert_eq!(txs[0].kind, BalanceType::Payments);
}

#[tokio::test]
async fn accumulates_and_rejects_non_positive_amount() {
    let repo = FakeBalances::default();
    let use_case = AddToCustomerBalanceUseCase::new(repo.clone());
    let customer_id = Uuid::new_v4();
    let user = Uuid::new_v4();

    use_case
        .execute(
            customer_id,
            BalanceType::Advanced,
            Decimal::from(10i64),
            BalanceType::Advanced,
            None,
            None,
            None,
            user,
        )
        .await
        .expect("first");
    let response = use_case
        .execute(
            customer_id,
            BalanceType::Advanced,
            Decimal::from(5i64),
            BalanceType::Advanced,
            None,
            None,
            None,
            user,
        )
        .await
        .expect("second");
    assert_eq!(response.total_balance, serde_json::json!(15));

    for amount in [Decimal::from(0i64), Decimal::from(-1i64)] {
        let error = use_case
            .execute(
                customer_id,
                BalanceType::Advanced,
                amount,
                BalanceType::Advanced,
                None,
                None,
                None,
                user,
            )
            .await
            .expect_err("invalid amount");
        assert!(matches!(error, BalanceError::Validation(_)));
    }
}
