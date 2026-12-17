use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::catalog::products::application::dto::request::ProductPriceRequest;

#[laravel::input]
#[serde(rename_all = "camelCase")]
pub struct ComponentRequest {
    pub component_product_id: Option<Uuid>,
    pub quantity: Option<Decimal>,
}

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreateProductRequest {
    pub code: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub composite: Option<bool>,
    pub purchase_price: Option<Decimal>,
    pub components: Option<Vec<ComponentRequest>>,
    pub product_prices: Option<Vec<ProductPriceRequest>>,
    pub base_unit: Option<String>,
    pub sell_by_lot: Option<bool>,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
}
