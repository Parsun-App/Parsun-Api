use app::features::sales::orders::{
    application::create::{
        request::create_order_request::CreateOrderRequest, use_case::create_order_use_case::CreateOrderUseCase,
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
async fn requires_customer_before_persisting() {
    let use_case = CreateOrderUseCase::new(FakeOrderRepository);
    let error = use_case
        .execute(
            CreateOrderRequest {
                customer_id: None,
                notes: None,
                lines: None,
            },
            Uuid::new_v4(),
        )
        .await
        .expect_err("missing customer");
    assert!(matches!(error, OrderError::Validation(_)));
}
