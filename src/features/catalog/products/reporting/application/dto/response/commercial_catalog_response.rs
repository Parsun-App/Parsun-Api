use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct CommercialCatalogResponse {
    pub product_id: Uuid,
    pub product_name: String,
    pub sku: String,
    pub description: Option<String>,
    pub photo: Option<String>,
    pub category_id: Uuid,
    pub category_name: String,
    pub base_unit: String,
    pub price: Option<Decimal>,
    pub price_type_name: Option<String>,
    pub stock: Option<f64>,
}
