use app::features::sales::orders::{
    application::update::{
        request::update_order_request::UpdateOrderRequest, use_case::update_order_use_case::UpdateOrderUseCase,
    },
    domain::{
        entity::order::{Order, OrderListFilters, OrderListProjection},
        exceptions::OrderError,
        repository::order_repository::OrderRepository,
    },
};
use uuid::Uuid;

#[derive(Clone, Default)]
struct FakeOrderRepository;

impl OrderRepository for FakeOrderRepository {
    async fn find_by_id(&self, _id: Uuid) -> Result<Option<Order>, OrderError> {
        Ok(None)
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

#[tokio::test]
async fn returns_not_found_for_missing_order() {
    let use_case = UpdateOrderUseCase::new(FakeOrderRepository);
    let error = use_case
        .execute(
            Uuid::new_v4(),
            UpdateOrderRequest {
                notes: Some("nuevo".into()),
                lines: None,
            },
        )
        .await
        .expect_err("missing");
    assert!(matches!(error, OrderError::NotFound(_)));
}
