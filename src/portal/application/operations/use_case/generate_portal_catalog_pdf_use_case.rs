use uuid::Uuid;

use super::list_products_use_case::ListProductsUseCase;
use crate::portal::application::exceptions::portal_exception::PortalError;
use crate::portal::application::domain::repository::*;
use crate::shared::infrastructure::report::messages;

pub struct GeneratePortalCatalogPdfUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> GeneratePortalCatalogPdfUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid) -> Result<Vec<u8>, PortalError> {
        let list_products = ListProductsUseCase::new(&self.repository);
        let page = list_products
            .execute(customer_id, None, None, 0, 10_000)
            .await?;
        let rows: Vec<Vec<String>> = page
            .content
            .iter()
            .map(|product| {
                vec![
                    product.code.clone(),
                    product.name.clone(),
                    format!("{}", messages::decimal_es(product.price, 2)),
                ]
            })
            .collect();
        let content = crate::shared::infrastructure::report::pdf::render(
            "Catalogo Comercial",
            &["Codigo", "Producto", "Precio"],
            &rows,
        );
        Ok(content)
    }
}
