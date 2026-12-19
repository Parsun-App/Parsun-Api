use std::sync::{Arc, Mutex};

use laravel::testing::prelude::*;

use app::features::sales::orders::{
    application::confirm::use_case::confirm_order_use_case::ConfirmOrderUseCase,
    domain::{
        entity::{
            order::{Order, OrderListFilters, OrderListProjection},
            order_line::OrderLine,
        },
        exceptions::OrderError,
        repository::order_repository::OrderRepository,
    },
};
use uuid::Uuid;

#[derive(Clone, Default)]
struct FakeOrderRepository(Arc<Mutex<Vec<Order>>>);

impl OrderRepository for FakeOrderRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Order>, OrderError> {
        Ok(self.0.lock().expect("lock").iter().find(|o| o.id() == id).cloned())
    }

    async fn save(&self, order: &Order) -> Result<Order, OrderError> {
        let mut orders = self.0.lock().expect("lock");
        match orders.iter_mut().find(|stored| stored.id() == order.id()) {
            Some(stored) => *stored = order.clone(),
            None => orders.push(order.clone()),
        }
        Ok(order.clone())
    }

    async fn delete_by_id(&self, _id: Uuid) -> Result<(), OrderError> {
        Ok(())
    }

    async fn next_sequence_for_year(&self, _year: i32) -> Result<i32, OrderError> {
        Ok(1)
    }

    async fn find_page(&self, _filters: &OrderListFilters) -> Result<(Vec<OrderListProjection>, i64), OrderError> {
        Ok((Vec::new(), 0))
    }
}

fn order() -> Order {
    Order::create(
        "ORD-2026-00001".into(),
        Uuid::new_v4(),
        "Cliente".into(),
        "J-12345678-9".into(),
        None,
        None,
        None,
        vec![OrderLine::create(
            Uuid::new_v4(),
            "Harina".into(),
            "P-001".into(),
            None,
            1.0,
            10.0,
            false,
            None,
            None,
            1.0,
            Vec::new(),
        )],
    )
    .expect("order")
}

#[laravel::test]
async fn confirms_draft_order_and_rejects_confirmed_or_missing(_app: Application) {
    let sample = order();
    let id = sample.id();
    let repository = FakeOrderRepository(Arc::new(Mutex::new(vec![sample])));
    let use_case = ConfirmOrderUseCase::new(repository);

    let response = use_case.execute(id).await.expect("confirmed");
    assert_eq!(response.status, "CONFIRMED");

    let error = use_case.execute(id).await.expect_err("already confirmed");
    assert!(matches!(error, OrderError::InvalidState(_)));

    let error = use_case.execute(Uuid::new_v4()).await.expect_err("missing");
    assert!(matches!(error, OrderError::NotFound(_)));
}
