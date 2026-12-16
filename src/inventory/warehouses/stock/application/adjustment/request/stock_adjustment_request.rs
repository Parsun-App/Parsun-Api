use laravel::numeric::Decimal;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct StockAdjustmentRequest {
    pub product_id: Option<String>,
    pub new_quantity: Option<Decimal>,
    pub notes: Option<String>,
}
