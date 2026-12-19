use std::sync::{Arc, Mutex};

use laravel::testing::prelude::*;

use app::features::sales::orders::{
    application::cancel::{
        request::cancel_order_request::CancelOrderRequest, use_case::cancel_order_use_case::CancelOrderUseCase,
    },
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
async fn cancels_and_rejects_blank_reason_or_missing(_app: Application) {
    let sample = order();
    let id = sample.id();
    let use_case = CancelOrderUseCase::new(FakeOrderRepository(Arc::new(Mutex::new(vec![sample]))));

    let error = use_case
        .execute(
            id,
            CancelOrderRequest {
                reason: Some("  ".into()),
            },
        )
        .await
        .expect_err("blank");
    assert!(matches!(error, OrderError::Validation(_)));

    let response = use_case
        .execute(
            id,
            CancelOrderRequest {
                reason: Some("Cliente desistio".into()),
            },
        )
        .await
        .expect("cancelled");
    assert_eq!(response.status, "CANCELLED");
    assert_eq!(response.cancelled_reason.as_deref(), Some("Cliente desistio"));

    let error = use_case
        .execute(
            Uuid::new_v4(),
            CancelOrderRequest {
                reason: Some("x".into()),
            },
        )
        .await
        .expect_err("missing");
    assert!(matches!(error, OrderError::NotFound(_)));
}
