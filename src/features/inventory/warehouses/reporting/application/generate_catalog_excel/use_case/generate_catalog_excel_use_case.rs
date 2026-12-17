use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::{CatalogGroupBy, CatalogPdfQuery};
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
        let mut rows: Vec<CatalogExcelRow> = items
            .into_iter()
            .map(|item| CatalogExcelRow {
                product_name: item.product_name,
                sku: item.sku,
                category_name: item.category_name,
                warehouse_name: item.warehouse_name,
                stock: item.quantity,
            })
            .collect();
        match query.group_by {
            CatalogGroupBy::Warehouse => rows.sort_by_cached_key(|row| {
                (
                    row.warehouse_name.to_lowercase(),
                    row.category_name.to_lowercase(),
                    row.product_name.to_lowercase(),
                )
            }),
            CatalogGroupBy::Product => rows.sort_by_cached_key(|row| {
                (
                    row.product_name.to_lowercase(),
                    row.warehouse_name.to_lowercase(),
                )
            }),
        }
        Ok(self.excel.generate_excel(&rows))
    }
}
