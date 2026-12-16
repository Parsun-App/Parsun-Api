use laravel::numeric::Decimal;

#[laravel::input]
#[serde(rename_all = "camelCase")]
pub struct WarehouseMinimumStockItem {
    pub warehouse_id: Option<String>,
    pub minimum_stock: Option<Decimal>,
}
