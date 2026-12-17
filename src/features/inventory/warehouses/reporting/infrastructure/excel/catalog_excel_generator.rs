use crate::features::inventory::warehouses::reporting::application::dto::response::catalog_excel_row::CatalogExcelRow;
use crate::features::inventory::warehouses::reporting::application::ports::out::catalog_excel_port::CatalogExcelPort;
use crate::shared::infrastructure::report::xlsx;

#[derive(Clone, Default)]
pub struct CatalogExcelGenerator;

impl CatalogExcelGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl CatalogExcelPort for CatalogExcelGenerator {
    fn generate_excel(&self, items: &[CatalogExcelRow]) -> Vec<u8> {
        let headers = ["SKU", "Product", "Category", "Type", "Status", "Total Stock"];
        let rows = items
            .iter()
            .map(|item| {
                vec![
                    item.sku.clone(),
                    item.product_name.clone(),
                    item.category_name.clone(),
                    if item.composite { "COMPOSITE".to_owned() } else { "SIMPLE".to_owned() },
                    if item.active { "ACTIVE".to_owned() } else { "INACTIVE".to_owned() },
                    format!("{}", item.total_stock),
                ]
            })
            .collect::<Vec<_>>();
        xlsx::render(&headers, &rows)
    }
}
