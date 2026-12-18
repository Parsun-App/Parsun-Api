pub mod insufficient_stock_exception;
pub mod product_not_in_warehouse_exception;

use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::management::application::exceptions::WarehouseError;

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum StockError {
    #[error("Product not found with id: {0}")]
    ProductNotFound(Uuid),
    #[error("Warehouse not found with id: {0}")]
    WarehouseNotFound(Uuid),
    #[error("Warehouse is not active: {0}")]
    WarehouseNotActive(Uuid),
    #[error(
        "Insufficient stock for product {product_id} in warehouse {warehouse_id}: available={available}, requested={requested}"
    )]
    InsufficientStock {
        product_id: Uuid,
        warehouse_id: Uuid,
        available: Decimal,
        requested: Decimal,
    },
    #[error("Product {product_id} has no stock record in warehouse {warehouse_id}")]
    ProductNotInWarehouse { product_id: Uuid, warehouse_id: Uuid },
    #[error("{0}")]
    Validation(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for StockError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

impl From<WarehouseError> for StockError {
    fn from(value: WarehouseError) -> Self {
        match value {
            WarehouseError::NotFound(id) => Self::WarehouseNotFound(id),
            WarehouseError::NotActive(id) => Self::WarehouseNotActive(id),
            WarehouseError::Validation(message) => Self::Validation(message),
            other => Self::Infrastructure(other.to_string()),
        }
    }
}
