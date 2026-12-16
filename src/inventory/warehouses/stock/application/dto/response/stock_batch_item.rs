use laravel::numeric::Decimal;

#[laravel::input]
#[serde(rename_all = "camelCase")]
pub struct StockBatchItem {
    pub product_id: Option<String>,
    pub quantity: Option<Decimal>,
    pub notes: Option<String>,
}
