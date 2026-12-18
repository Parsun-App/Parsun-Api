use uuid::Uuid;

use super::postgres_portal_repository::PostgresPortalRepository;
use crate::features::portal::application::domain::entity::Order;
use crate::features::portal::application::domain::repository::OrderRepository;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::repositories::order_queries;

impl OrderRepository for PostgresPortalRepository {
    async fn list_orders(
        &self,
        customer_id: Uuid,
        date_from: Option<&str>,
        date_to: Option<&str>,
        status: Option<&str>,
        product_id: Option<Uuid>,
        category_id: Option<Uuid>,
        search: Option<&str>,
        order_by: Option<&str>,
        order_dir: Option<&str>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<Order>, i64), PortalError> {
        order_queries::list_orders(
            customer_id,
            date_from,
            date_to,
            status,
            product_id,
            category_id,
            search,
            order_by,
            order_dir,
            page,
            size,
        )
        .await
    }

    async fn list_all_orders_for_customer(&self, customer_id: Uuid) -> Result<Vec<Order>, PortalError> {
        order_queries::list_all_orders_for_customer(customer_id).await
    }

    async fn find_order_by_id(&self, id: Uuid) -> Result<Option<Order>, PortalError> {
        order_queries::find_order_by_id(id).await
    }

    async fn next_order_number(&self, year: i32) -> Result<i32, PortalError> {
        order_queries::next_order_number(year).await
    }

    async fn insert_order(&self, order: &Order) -> Result<(), PortalError> {
        order_queries::insert_order(order).await
    }

    async fn replace_order_lines(&self, order: &Order) -> Result<(), PortalError> {
        order_queries::replace_order_lines(order).await
    }

    async fn update_order_header(&self, order: &Order) -> Result<(), PortalError> {
        order_queries::update_order_header(order).await
    }

    async fn cancel_order(&self, id: Uuid, reason: &str) -> Result<(), PortalError> {
        order_queries::cancel_order(id, reason).await
    }

    async fn confirm_order(&self, id: Uuid) -> Result<(), PortalError> {
        order_queries::confirm_order(id).await
    }
}
