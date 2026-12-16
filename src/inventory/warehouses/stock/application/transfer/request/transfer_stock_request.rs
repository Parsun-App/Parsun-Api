use laravel::numeric::Decimal;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct TransferStockRequest {
    pub product_id: Option<String>,
    pub destination_warehouse_id: Option<String>,
    pub quantity: Option<Decimal>,
    pub notes: Option<String>,
}
