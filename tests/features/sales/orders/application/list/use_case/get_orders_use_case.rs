use std::sync::{Arc, Mutex};

use app::features::sales::orders::{
    application::list::use_case::get_orders_use_case::GetOrdersUseCase,
    domain::{
        entity::order::{Order, OrderListFilters},
        exceptions::OrderError,
        repository::order_repository::OrderRepository,
    },
};
use uuid::Uuid;

#[derive(Clone, Default)]
struct FakeOrderRepository {
    last_filters: Arc<Mutex<Option<(Option<String>, i64, String, bool)>>>,
}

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

    async fn find_page(
        &self,
        filters: &OrderListFilters,
    ) -> Result<
        (
            Vec<app::features::sales::orders::domain::entity::order::OrderListProjection>,
            i64,
        ),
        OrderError,
    > {
        *self.last_filters.lock().expect("lock") = Some((
            filters.status.clone(),
            filters.size,
            filters.order_by.clone(),
            filters.require_stock_assigned_customer_draft,
        ));
        Ok((Vec::new(), 0))
    }
}

#[tokio::test]
async fn normalizes_status_and_rejects_unknown_action() {
    let repository = FakeOrderRepository::default();
    let use_case = GetOrdersUseCase::new(repository.clone());

    use_case
        .execute_page(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            200,
            Some("orderNumber".into()),
            Some("asc".into()),
            Some("CONFIRM".into()),
        )
        .await
        .expect("page");
    let filters = repository.last_filters.lock().expect("lock").clone().expect("filters");
    assert_eq!(filters.0.as_deref(), Some("DRAFTS"));
    assert_eq!(filters.1, 200);
    assert_eq!(filters.2, "orderNumber");
    assert!(filters.3);

    use_case
        .execute_page(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            10,
            None,
            None,
            Some("CANCEL".into()),
        )
        .await
        .expect("page");
    let filters = repository.last_filters.lock().expect("lock").clone().expect("filters");
    assert_eq!(filters.0.as_deref(), Some("DRAFT,CUSTOMER_DRAFT,CONFIRMED"));

    use_case
        .execute_page(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            10,
            None,
            None,
            Some("ASSIGN_STOCK".into()),
        )
        .await
        .expect("page");
    let filters = repository.last_filters.lock().expect("lock").clone().expect("filters");
    assert_eq!(filters.0.as_deref(), Some("CUSTOMER_DRAFT"));

    use_case
        .execute_page(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            10,
            None,
            None,
            Some("CONVERT_TO_INVOICE".into()),
        )
        .await
        .expect("page");
    let filters = repository.last_filters.lock().expect("lock").clone().expect("filters");
    assert_eq!(filters.0.as_deref(), Some("CONFIRMED"));

    let error = use_case
        .execute_page(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            10,
            None,
            None,
            Some("BAD".into()),
        )
        .await
        .expect_err("invalid");
    assert!(matches!(error, OrderError::Validation(_)));
}
