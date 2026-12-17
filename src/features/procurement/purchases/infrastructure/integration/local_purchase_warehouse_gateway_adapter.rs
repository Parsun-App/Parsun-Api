use laravel::db;
use uuid::Uuid;

use crate::features::procurement::purchases::application::ports::out::purchase_warehouse_gateway::{
    PurchaseWarehouseGateway, Stock, Warehouse,
};
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[derive(Clone, Default)]
pub struct LocalPurchaseWarehouseGatewayAdapter;

impl LocalPurchaseWarehouseGatewayAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[derive(Debug, db::FromRow)]
struct WarehouseRow {
    id: Uuid,
    code: String,
    name: String,
}

impl From<WarehouseRow> for Warehouse {
    fn from(row: WarehouseRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
        }
    }
}

impl PurchaseWarehouseGateway for LocalPurchaseWarehouseGatewayAdapter {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, PurchaseError> {
        let row: Option<WarehouseRow> = db::query!(
            "SELECT id, code, name FROM warehouses WHERE id = {id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(Warehouse::from))
    }

    async fn active_warehouses(&self) -> Result<Vec<Warehouse>, PurchaseError> {
        let rows: Vec<WarehouseRow> = db::query!(
            "SELECT id, code, name FROM warehouses WHERE active = true ORDER BY code"
        )
        .select_as()
        .await?;
        Ok(rows.into_iter().map(Warehouse::from).collect())
    }

    async fn find_by_product_id(&self, product_id: Uuid) -> Result<Vec<Stock>, PurchaseError> {
        #[derive(Debug, db::FromRow)]
        struct StockRow {
            warehouse_id: Uuid,
            quantity: f64,
            reserved: f64,
            available: f64,
        }
        let rows: Vec<StockRow> = db::query!(
            "SELECT warehouse_id, quantity::double precision AS quantity,
                    reserved::double precision AS reserved,
                    (quantity - reserved)::double precision AS available
             FROM warehouse_stock WHERE product_id = {product_id}"
        )
        .select_as()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| Stock {
                warehouse_id: row.warehouse_id,
                quantity: row.quantity,
                reserved: row.reserved,
                available: row.available,
            })
            .collect())
    }
}
