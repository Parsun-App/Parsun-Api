use crate::inventory::warehouses::reporting::application::dto::response::catalog_excel_row::CatalogExcelRow;

pub trait CatalogExcelPort {
    fn generate_excel(&self, items: &[CatalogExcelRow]) -> Vec<u8>;
}
