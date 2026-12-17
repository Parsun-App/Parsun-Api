use uuid::Uuid;

use crate::features::portal::application::dto::response::PortalProductResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::customer_response_mapper::CustomerResponseMapper;
use crate::features::portal::application::domain::repository::*;
use crate::shared::dto::PageResponse;

pub struct ListProductsUseCase<'a, R: PortalRepository> {
    repository: &'a R,
}

impl<'a, R: PortalRepository> ListProductsUseCase<'a, R> {
    pub fn new(repository: &'a R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        search: Option<String>,
        category_id: Option<Uuid>,
        page: i64,
        size: i64,
    ) -> Result<PageResponse<PortalProductResponse>, PortalError> {
        let page = page.max(0);
        let size = if size <= 0 { 20 } else { size.min(10_000) };
        let search = search
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let (products, total) = self
            .repository
            .list_products(customer_id, search.as_deref(), category_id, page, size)
            .await?;
        let content = products
            .iter()
            .map(CustomerResponseMapper::to_product)
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}
