use uuid::Uuid;

use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::domain::entity::Order;

#[allow(async_fn_in_trait)]
pub trait OrderRepository {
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
    ) -> Result<(Vec<Order>, i64), PortalError>;
    async fn list_all_orders_for_customer(&self, customer_id: Uuid) -> Result<Vec<Order>, PortalError>;
    async fn find_order_by_id(&self, id: Uuid) -> Result<Option<Order>, PortalError>;
    async fn next_order_number(&self, year: i32) -> Result<i32, PortalError>;
    async fn insert_order(&self, order: &Order) -> Result<(), PortalError>;
    async fn replace_order_lines(&self, order: &Order) -> Result<(), PortalError>;
    async fn update_order_header(&self, order: &Order) -> Result<(), PortalError>;
    async fn cancel_order(&self, id: Uuid, reason: &str) -> Result<(), PortalError>;
    async fn confirm_order(&self, id: Uuid) -> Result<(), PortalError>;
}
