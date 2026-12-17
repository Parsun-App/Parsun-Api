use std::sync::{Arc, Mutex};

use app::features::sales::orders::{
    application::delete::use_case::delete_order_use_case::DeleteOrderUseCase,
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

    async fn delete_by_id(&self, id: Uuid) -> Result<(), OrderError> {
        self.0.lock().expect("lock").retain(|order| order.id() != id);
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

#[tokio::test]
async fn deletes_draft_order_and_rejects_locked_or_missing() {
    let sample = order();
    let id = sample.id();
    let repository = FakeOrderRepository(Arc::new(Mutex::new(vec![sample])));
    let use_case = DeleteOrderUseCase::new(repository.clone());
    use_case.execute(id).await.expect("deleted");
    assert!(repository.find_by_id(id).await.expect("query").is_none());

    let mut confirmed = order();
    let confirmed_id = confirmed.id();
    confirmed.confirm().expect("confirm");
    let use_case = DeleteOrderUseCase::new(FakeOrderRepository(Arc::new(Mutex::new(vec![confirmed]))));
    let error = use_case.execute(confirmed_id).await.expect_err("locked");
    assert!(matches!(error, OrderError::CannotDelete(_, _)));

    let use_case = DeleteOrderUseCase::new(FakeOrderRepository::default());
    let error = use_case.execute(Uuid::new_v4()).await.expect_err("missing");
    assert!(matches!(error, OrderError::NotFound(_)));
}
