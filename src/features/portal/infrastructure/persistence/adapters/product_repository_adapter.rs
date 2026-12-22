use uuid::Uuid;

use super::postgres_portal_repository::PostgresPortalRepository;
use crate::features::portal::application::domain::entity::{OrderProductInfo, Product};
use crate::features::portal::application::domain::repository::ProductRepository;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::repositories::product_queries;

impl ProductRepository for PostgresPortalRepository {
    async fn product_accessible(&self, customer_id: Uuid, product_id: Uuid) -> Result<bool, PortalError> {
        product_queries::product_accessible(customer_id, product_id).await
    }

    async fn list_products(
        &self,
        customer_id: Uuid,
        search: Option<&str>,
        category_id: Option<Uuid>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<Product>, i64), PortalError> {
        product_queries::list_products(customer_id, search, category_id, page, size).await
    }

    async fn find_product_for_order(&self, product_id: Uuid) -> Result<Option<OrderProductInfo>, PortalError> {
        product_queries::find_product_for_order(product_id).await
    }

    async fn list_catalog_products(
        &self,
        customer_id: Uuid,
        category_ids: Option<&[Uuid]>,
    ) -> Result<Vec<Product>, PortalError> {
        product_queries::list_catalog_products(customer_id, category_ids).await
    }
}
