use uuid::Uuid;

use crate::features::portal::application::domain::entity::{OrderProductInfo, Product};
use crate::features::portal::application::exceptions::portal_exception::PortalError;

#[allow(async_fn_in_trait)]
pub trait ProductRepository {
    async fn product_accessible(&self, customer_id: Uuid, product_id: Uuid) -> Result<bool, PortalError>;
    async fn list_products(
        &self,
        customer_id: Uuid,
        search: Option<&str>,
        category_id: Option<Uuid>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<Product>, i64), PortalError>;
    async fn find_product_for_order(&self, product_id: Uuid) -> Result<Option<OrderProductInfo>, PortalError>;
    async fn list_catalog_products(
        &self,
        customer_id: Uuid,
        category_ids: Option<&[Uuid]>,
    ) -> Result<Vec<Product>, PortalError>;
}
