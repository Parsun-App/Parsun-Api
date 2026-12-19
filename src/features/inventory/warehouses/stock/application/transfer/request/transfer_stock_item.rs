use laravel::numeric::Decimal;

#[laravel::input]
#[serde(rename_all = "camelCase")]
pub struct TransferStockItem {
    pub product_id: Option<String>,
    pub quantity: Option<Decimal>,
}
