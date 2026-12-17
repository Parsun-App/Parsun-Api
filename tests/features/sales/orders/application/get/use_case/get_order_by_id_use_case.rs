use app::features::sales::orders::{
    application::get::use_case::get_order_by_id_use_case::GetOrderByIdUseCase,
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
async fn returns_not_found_without_hitting_customer_queries() {
    let use_case = GetOrderByIdUseCase::new(FakeOrderRepository);
    let error = use_case.execute(Uuid::new_v4()).await.expect_err("missing");
    assert!(matches!(error, OrderError::NotFound(_)));
}
