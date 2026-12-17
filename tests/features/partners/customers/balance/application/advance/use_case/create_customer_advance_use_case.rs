use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::features::partners::customers::balance::application::advance::use_case::create_customer_advance_use_case::CreateCustomerAdvanceUseCase;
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
async fn creates_advance_with_default_and_custom_description() {
    let repo = FakeBalances::default();
    let use_case = CreateCustomerAdvanceUseCase::new(repo.clone());
    let customer_id = Uuid::new_v4();
    let user = Uuid::new_v4();

    let response = use_case
        .execute(customer_id, Decimal::from(100i64), Some(Uuid::new_v4()), None, user)
        .await
        .expect("advance");
    assert_eq!(response.total_balance, serde_json::json!(100));
    let txs = repo.transactions();
    assert_eq!(txs[0].kind, BalanceType::Advanced);
    assert_eq!(txs[0].number.as_deref(), Some("Anticipo de cliente"));

    let response = use_case
        .execute(customer_id, Decimal::from(50i64), None, Some("Custom".into()), user)
        .await
        .expect("advance");
    assert_eq!(response.total_balance, serde_json::json!(150));
    assert_eq!(repo.transactions()[1].number.as_deref(), Some("Custom"));
}
