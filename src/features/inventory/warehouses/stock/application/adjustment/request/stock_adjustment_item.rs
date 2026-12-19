use laravel::numeric::Decimal;

#[laravel::input]
#[serde(rename_all = "camelCase")]
pub struct StockAdjustmentItem {
    pub product_id: Option<String>,
    pub adjustment: Option<Decimal>,
}
