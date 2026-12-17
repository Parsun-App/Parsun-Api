use std::collections::HashSet;

use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::catalog::products::domain::entity::product::Product;
use crate::features::catalog::products::domain::exceptions::ProductError;

#[derive(Debug, Clone)]
pub struct StockRecord {
    pub warehouse_id: Uuid,
    pub warehouse_code: Option<String>,
    pub warehouse_name: String,
    pub warehouse_exists: bool,
    pub quantity: Decimal,
    pub reserved: Decimal,
    pub available: Decimal,
    pub minimum_stock: Decimal,
    pub last_movement_at: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ProductListRow {
    pub product: Product,
    pub category_name: String,
}

#[derive(Debug, Clone)]
pub struct ProductListFilters {
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub active: Option<bool>,
    pub composite: Option<bool>,
    pub low_stock_ids: Option<(HashSet<Uuid>, bool)>,
    pub page: i64,
    pub size: i64,
    pub order_by: String,
    pub order_dir: String,
}

#[derive(Debug, Clone)]
pub struct ProductOrderFilters {
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub composite: Option<bool>,
    pub product_ids_filter: Option<(HashSet<Uuid>, bool)>,
    pub page: i64,
    pub size: i64,
}

#[allow(async_fn_in_trait)]
pub trait ProductRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Product>, ProductError>;
    async fn insert(&self, product: &Product) -> Result<Product, ProductError>;
    async fn update(&self, product: &Product) -> Result<Product, ProductError>;
    async fn delete(&self, id: Uuid) -> Result<(), ProductError>;
    async fn exists_by_code(&self, code: &str, exclude: Option<Uuid>) -> Result<bool, ProductError>;
    async fn generate_next_code(&self) -> Result<String, ProductError>;
    async fn delete_component_references_by_product_id(
        &self,
        product_id: Uuid,
    ) -> Result<(), ProductError>;
    async fn find_ids_with_references(
        &self,
        ids: &[Uuid],
    ) -> Result<HashSet<Uuid>, ProductError>;
    async fn find_external_reference_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<HashSet<Uuid>, ProductError>;
    async fn list_with_filters(
        &self,
        filters: ProductListFilters,
    ) -> Result<(Vec<ProductListRow>, i64), ProductError>;
    async fn list_for_order(
        &self,
        filters: ProductOrderFilters,
    ) -> Result<(Vec<ProductListRow>, i64), ProductError>;
    async fn find_low_stock_product_ids(&self) -> Result<HashSet<Uuid>, ProductError>;
    async fn find_low_stock_ids_for_products(
        &self,
        product_ids: &[Uuid],
    ) -> Result<HashSet<Uuid>, ProductError>;
    async fn find_stock_by_product_id(
        &self,
        product_id: Uuid,
    ) -> Result<Vec<StockRecord>, ProductError>;
    async fn find_customer_price_type(
        &self,
        customer_id: Uuid,
    ) -> Result<Option<Uuid>, ProductError>;
    async fn accessible_warehouse_ids(
        &self,
        customer_id: Uuid,
    ) -> Result<HashSet<Uuid>, ProductError>;
    async fn available_product_ids(
        &self,
        warehouse_ids: &HashSet<Uuid>,
    ) -> Result<HashSet<Uuid>, ProductError>;
    async fn category_name(&self, id: Uuid) -> Result<Option<String>, ProductError>;
    async fn require_category(&self, id: Uuid) -> Result<String, ProductError>;
    async fn price_type_name(&self, id: Uuid) -> Result<Option<String>, ProductError>;
    async fn require_price_type(&self, id: Uuid) -> Result<(), ProductError>;
    async fn existing_price_type_ids(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, ProductError>;
    async fn company_units_enabled(&self) -> Result<bool, ProductError>;
    async fn company_sell_by_lot_enabled(&self) -> Result<bool, ProductError>;
    async fn is_unit_enabled(&self, unit: &str) -> Result<bool, ProductError>;
}
