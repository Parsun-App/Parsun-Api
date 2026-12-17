pub mod composite_product_cannot_be_component_exception;
pub mod duplicate_product_code_exception;
pub mod duplicate_product_component_exception;
pub mod product_has_associated_records_exception;
pub mod product_has_stock_exception;
pub mod product_not_found_exception;

pub use crate::features::catalog::products::domain::exceptions::ProductError;
