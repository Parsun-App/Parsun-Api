use app::features::partners::customers::balance::domain::entity::balance_transaction::BalanceTransaction;
use app::features::partners::customers::balance::domain::entity::customer_balance::CustomerBalance;
use app::features::partners::customers::balance::domain::repository::customer_balance_repository::CustomerBalanceRepository;
use app::features::partners::customers::balance::domain::valueobjects::balance_type::BalanceType;
use app::features::partners::customers::balance::infrastructure::persistence::adapters::customer_balance_repository_adapter::CustomerBalanceRepositoryAdapter;
use laravel::db;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_id;

async fn insert_customer() -> Uuid {
    let id = Uuid::new_v4();
    let code: i64 = db::query!("SELECT COALESCE(MAX(code), 0) + 1 FROM customers")
        .scalar::<i64>()
        .await
        .expect("code")
        .unwrap_or(1);
    let n = (Uuid::new_v4().as_u128() % 100_000_000) as u32;
    let rif = format!("J-{n:08}-{}", n % 10);
    db::query!(
        "INSERT INTO customers (id, code, legal_name, type, rif, alias, credit_days, credit_limit, notes, active, portal_access, created_at, updated_at) \
         VALUES ({id}, {code}, 'Balance Corp', 'BUSINESS', {rif}, 'Balance', 0, 0, 'Test', true, false, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await
    .expect("customer");
    id
}

#[laravel::test]
async fn saves_updates_and_finds_balance_by_customer(_app: Application) {
    let repo = CustomerBalanceRepositoryAdapter::new();
    let customer_id = insert_customer().await;

    let mut balance = CustomerBalance::create(customer_id);
    balance.add_to_balance(&Decimal::from(25i64)).expect("add");
    let saved = repo.save(&balance).await.expect("saved");
    assert_eq!(saved.total_balance, Decimal::from(25i64));
    assert!(saved.created_at.is_some());

    let found = repo
        .find_by_customer_id(customer_id)
        .await
        .expect("query")
        .expect("found");
    assert_eq!(found.id, saved.id);
    assert_eq!(found.total_balance, Decimal::from(25i64));

    let mut updated = found.clone();
    updated.add_to_balance(&Decimal::from(5i64)).expect("add");
    let saved = repo.save(&updated).await.expect("updated");
    assert_eq!(saved.total_balance, Decimal::from(30i64));
    assert_eq!(
        repo.find_by_customer_id(customer_id)
            .await
            .expect("query")
            .expect("found")
            .total_balance,
        Decimal::from(30i64)
    );
}

#[laravel::test]
async fn saves_and_paginates_transactions(_app: Application) {
    let repo = CustomerBalanceRepositoryAdapter::new();
    let customer_id = insert_customer().await;
    let created_by = admin_id();

    for index in 0..2 {
        let tx = BalanceTransaction::create(
            customer_id,
            BalanceType::Advanced,
            Decimal::from(10i64 + index),
            BalanceType::Advanced,
            None,
            Some(format!("ADV-{index}")),
            None,
            created_by,
        );
        let saved = repo.save_transaction(&tx).await.expect("saved");
        assert_eq!(saved.id, tx.id);
        assert!(saved.created_at.is_some());
    }

    let (rows, total) = repo
        .find_transactions_by_customer_id(customer_id, 0, 1)
        .await
        .expect("list");
    assert_eq!(total, 2);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, BalanceType::Advanced);

    let (rows, total) = repo
        .find_transactions_by_customer_id(customer_id, 1, 1)
        .await
        .expect("list");
    assert_eq!(total, 2);
    assert_eq!(rows.len(), 1);
}
