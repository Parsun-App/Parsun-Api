use uuid::Uuid;

use crate::features::catalog::products::reporting::application::dto::response::CommercialCatalogResponse;
use crate::features::catalog::products::reporting::application::ports::r#out::commercial_catalog_pdf_port::CommercialCatalogPdfPort;
use crate::features::portal::application::domain::repository::PortalRepository;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::money;
use crate::features::portal::reporting::application::portal_pdf_file::PortalPdfFile;
use crate::shared::infrastructure::report::messages::file_name;

pub struct GeneratePortalCatalogPdfUseCase<R: PortalRepository, P: CommercialCatalogPdfPort> {
    repository: R,
    pdf_port: P,
}

impl<R: PortalRepository, P: CommercialCatalogPdfPort> GeneratePortalCatalogPdfUseCase<R, P> {
    pub fn new(repository: R, pdf_port: P) -> Self {
        Self { repository, pdf_port }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        category_ids: Option<&[Uuid]>,
    ) -> Result<PortalPdfFile, PortalError> {
        let products = self
            .repository
            .list_catalog_products(customer_id, category_ids)
            .await?;
        let items: Vec<CommercialCatalogResponse> = products
            .into_iter()
            .map(|product| CommercialCatalogResponse {
                product_id: product.id,
                product_name: product.name,
                sku: product.code,
                description: product.description,
                photo: product.photo,
                category_id: product.category_id.unwrap_or_default(),
                category_name: product.category_name,
                base_unit: "UNIT".to_owned(),
                price: Some(product.price),
                price_type_name: None,
                stock: Some(money(&product.available_stock)),
            })
            .collect();
        let bytes = self
            .pdf_port
            .generate_pdf(&items)
            .await
            .map_err(|error| PortalError::Infrastructure(error.to_string()))?;
        Ok(PortalPdfFile {
            file_name: file_name("shared.reports.files.commercialCatalog", None, "pdf"),
            bytes,
        })
    }
}
