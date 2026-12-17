use laravel::db;
use uuid::Uuid;

use crate::features::procurement::purchases::application::ports::out::purchase_product_gateway::{
    ProductEntry, PurchaseProductGateway,
};
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[derive(Clone, Default)]
pub struct LocalPurchaseProductGatewayAdapter;

impl LocalPurchaseProductGatewayAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl PurchaseProductGateway for LocalPurchaseProductGatewayAdapter {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductEntry>, PurchaseError> {
        #[derive(Debug, db::FromRow)]
        struct ProductRow {
            id: Uuid,
            code: String,
            name: String,
            base_unit: String,
            sell_by_lot: bool,
            lot_type: Option<String>,
            units_per_lot: Option<i32>,
        }
        let row: Option<ProductRow> = db::query!(
            "SELECT id, code, name, COALESCE(base_unit, 'UNIT') AS base_unit,
                    sell_by_lot, lot_type, units_per_lot
             FROM products WHERE id = {id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(|row| ProductEntry {
            id: row.id,
            code: row.code,
            name: row.name,
            base_unit: row.base_unit,
            sell_by_lot: row.sell_by_lot,
            lot_type: row.lot_type,
            units_per_lot: row.units_per_lot,
        }))
    }
}
