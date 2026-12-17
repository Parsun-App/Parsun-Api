use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::features::partners::customers::balance::application::consume::use_case::consume_customer_balance_use_case::ConsumeCustomerBalanceUseCase;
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
async fn consumes_balance_and_records_negative_transaction() {
    let repo = FakeBalances::default();
    let customer_id = Uuid::new_v4();
    let mut balance = CustomerBalance::create(customer_id);
    balance.add_to_balance(&Decimal::from(50i64)).expect("add");
    repo.save(&balance).await.expect("save");
    let use_case = ConsumeCustomerBalanceUseCase::new(repo.clone());

    let response = use_case
        .execute(
            customer_id,
            BalanceType::Refund,
            Decimal::from(20i64),
            BalanceType::Refund,
            None,
            None,
            None,
            Uuid::new_v4(),
        )
        .await
        .expect("consumed");
    assert_eq!(response.total_balance, serde_json::json!(30));
    let txs = repo.transactions.lock().expect("lock").clone();
    assert_eq!(txs[0].amount, Decimal::from(-20i64));
}

#[tokio::test]
async fn rejects_missing_and_insufficient_balance() {
    let use_case = ConsumeCustomerBalanceUseCase::new(FakeBalances::default());
    let customer_id = Uuid::new_v4();
    let error = use_case
        .execute(
            customer_id,
            BalanceType::Refund,
            Decimal::from(10i64),
            BalanceType::Refund,
            None,
            None,
            None,
            Uuid::new_v4(),
        )
        .await
        .expect_err("missing");
    assert!(matches!(error, BalanceError::NotFound(id) if id == customer_id));

    let repo = FakeBalances::default();
    let mut balance = CustomerBalance::create(customer_id);
    balance.add_to_balance(&Decimal::from(5i64)).expect("add");
    repo.save(&balance).await.expect("save");
    let use_case = ConsumeCustomerBalanceUseCase::new(repo);
    let error = use_case
        .execute(
            customer_id,
            BalanceType::Refund,
            Decimal::from(10i64),
            BalanceType::Refund,
            None,
            None,
            None,
            Uuid::new_v4(),
        )
        .await
        .expect_err("insufficient");
    assert!(matches!(error, BalanceError::Validation(_)));
}
