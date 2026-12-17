use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::features::partners::customers::balance::application::get::use_case::get_customer_balance_use_case::GetCustomerBalanceUseCase;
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
        customer_id: Uuid,
        page: i64,
        size: i64,
    ) -> Result<(Vec<BalanceTransaction>, i64), BalanceError> {
        let transactions: Vec<BalanceTransaction> = self
            .transactions
            .lock()
            .expect("lock")
            .iter()
            .filter(|t| t.customer_id == customer_id)
            .cloned()
            .collect();
        let total = transactions.len() as i64;
        let start = (page.max(0) * size.max(1)) as usize;
        let end = start.saturating_add(size.max(1) as usize).min(transactions.len());
        let rows = if start >= transactions.len() {
            Vec::new()
        } else {
            transactions[start..end].to_vec()
        };
        Ok((rows, total))
    }
}

#[tokio::test]
async fn returns_empty_balance_when_missing() {
    let use_case = GetCustomerBalanceUseCase::new(FakeBalances::default());
    let customer_id = Uuid::new_v4();
    let response = use_case.execute(customer_id).await.expect("balance");
    assert_eq!(response.customer_id, customer_id);
    assert_eq!(response.total_balance, serde_json::json!(0));
}

#[tokio::test]
async fn returns_existing_balance_and_paginated_transactions() {
    let repo = FakeBalances::default();
    let customer_id = Uuid::new_v4();
    let mut balance = CustomerBalance::create(customer_id);
    balance.add_to_balance(&Decimal::from(20i64)).expect("add");
    repo.save(&balance).await.expect("save");
    for _ in 0..2 {
        let tx = BalanceTransaction::create(
            customer_id,
            BalanceType::Advanced,
            Decimal::from(10i64),
            BalanceType::Advanced,
            None,
            None,
            None,
            Uuid::new_v4(),
        );
        repo.save_transaction(&tx).await.expect("save tx");
    }
    let use_case = GetCustomerBalanceUseCase::new(repo);

    let response = use_case.execute(customer_id).await.expect("balance");
    assert_eq!(response.total_balance, serde_json::json!(20));

    let page = use_case
        .get_transactions(customer_id, 0, 1)
        .await
        .expect("transactions");
    assert_eq!(page.total_elements, 2);
    assert_eq!(page.content.len(), 1);
    assert_eq!(page.content[0].kind, "ADVANCED");

    let error = use_case.get_transactions(customer_id, -1, 10).await.expect_err("page");
    assert!(matches!(error, BalanceError::Validation(_)));
    let error = use_case.get_transactions(customer_id, 0, 0).await.expect_err("size");
    assert!(matches!(error, BalanceError::Validation(_)));
}
