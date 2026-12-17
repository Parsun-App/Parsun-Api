use std::collections::HashMap;

use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::CatalogPdfQuery;
use crate::features::inventory::warehouses::reporting::application::dto::response::catalog_excel_row::CatalogExcelRow;
use crate::features::inventory::warehouses::reporting::application::ports::out::catalog_excel_port::CatalogExcelPort;
use crate::features::inventory::warehouses::reporting::application::ports::out::catalog_report_repository_port::CatalogReportRepositoryPort;

pub struct GenerateCatalogExcelUseCase<R: CatalogReportRepositoryPort, P: CatalogExcelPort> {
    repository: R,
    excel: P,
}

impl<R: CatalogReportRepositoryPort, P: CatalogExcelPort> GenerateCatalogExcelUseCase<R, P> {
    pub fn new(repository: R, excel: P) -> Self {
        Self { repository, excel }
    }

    pub async fn execute(&self, query: CatalogPdfQuery) -> Result<Vec<u8>, ReportError> {
        let items = self.repository.find_all_for_excel(&query).await?;
        let mut by_product: HashMap<uuid::Uuid, CatalogExcelRow> = HashMap::new();
        for item in items {
            let incoming = CatalogExcelRow {
                product_name: item.product_name.clone(),
                sku: item.sku.clone(),
                category_name: item.category_name.clone(),
                composite: item.composite,
                total_stock: item.quantity,
                active: item.active,
            };
            let incoming_total = incoming.total_stock;
            by_product
                .entry(item.product_id)
                .and_modify(|current| current.total_stock += incoming_total)
                .or_insert(incoming);
        }
        let mut rows: Vec<CatalogExcelRow> = by_product.into_values().collect();
        rows.sort_by(|left, right| left.product_name.to_lowercase().cmp(&right.product_name.to_lowercase()));
        Ok(self.excel.generate_excel(&rows))
    }
}
