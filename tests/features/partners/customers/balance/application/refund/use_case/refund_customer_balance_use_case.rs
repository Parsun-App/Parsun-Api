use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::features::partners::customers::balance::application::refund::use_case::refund_customer_balance_use_case::RefundCustomerBalanceUseCase;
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
async fn refunds_balance_with_default_description() {
    let repo = FakeBalances::default();
    let customer_id = Uuid::new_v4();
    let mut balance = CustomerBalance::create(customer_id);
    balance.add_to_balance(&Decimal::from(80i64)).expect("add");
    repo.save(&balance).await.expect("save");
    let use_case = RefundCustomerBalanceUseCase::new(repo.clone());

    let response = use_case
        .execute(
            customer_id,
            Decimal::from(30i64),
            Some(Uuid::new_v4()),
            Some("  ".into()),
            Uuid::new_v4(),
        )
        .await
        .expect("refund");
    assert_eq!(response.total_balance, serde_json::json!(50));
    let txs = repo.transactions();
    assert_eq!(txs[0].kind, BalanceType::Refund);
    assert_eq!(txs[0].number.as_deref(), Some("Devolución de saldo a favor"));
}

#[tokio::test]
async fn refund_fails_when_no_balance_or_insufficient() {
    let use_case = RefundCustomerBalanceUseCase::new(FakeBalances::default());
    let error = use_case
        .execute(Uuid::new_v4(), Decimal::from(10i64), None, None, Uuid::new_v4())
        .await
        .expect_err("missing");
    assert!(matches!(error, BalanceError::NotFound(_)));

    let repo = FakeBalances::default();
    let customer_id = Uuid::new_v4();
    let balance = CustomerBalance::create(customer_id);
    repo.save(&balance).await.expect("save");
    let use_case = RefundCustomerBalanceUseCase::new(repo);
    let error = use_case
        .execute(customer_id, Decimal::from(10i64), None, None, Uuid::new_v4())
        .await
        .expect_err("insufficient");
    assert!(matches!(error, BalanceError::Validation(_)));
}
