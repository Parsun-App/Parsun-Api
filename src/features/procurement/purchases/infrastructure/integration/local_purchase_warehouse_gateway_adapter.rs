use laravel::db;
use uuid::Uuid;

use crate::features::procurement::purchases::application::ports::out::purchase_warehouse_gateway::{
    PurchaseProcesses, PurchaseWarehouseGateway, Stock, Warehouse,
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
        let row: Option<WarehouseRow> = db::query!("SELECT id, code, name FROM warehouses WHERE id = {id}")
            .select_one_as()
            .await?;
        Ok(row.map(Warehouse::from))
    }

    async fn active_warehouses(&self) -> Result<Vec<Warehouse>, PurchaseError> {
        let rows: Vec<WarehouseRow> =
            db::query!("SELECT id, code, name FROM warehouses WHERE active = true ORDER BY code")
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
            minimum_stock: f64,
        }
        let rows: Vec<StockRow> = db::query!(
            "SELECT warehouse_id, quantity::double precision AS quantity,
                    reserved::double precision AS reserved,
                    (quantity - reserved)::double precision AS available,
                    minimum_stock::double precision AS minimum_stock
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
                minimum_stock: row.minimum_stock,
            })
            .collect())
    }

    async fn product_purchase_processes(
        &self,
        product_id: Uuid,
    ) -> Result<PurchaseProcesses, PurchaseError> {
        #[derive(Debug, db::FromRow)]
        struct ProcessRow {
            status: String,
            quantity: f64,
        }
        let purchase_rows: Vec<ProcessRow> = db::query!(
            "SELECT p.status, SUM(pla.quantity)::double precision AS quantity
             FROM purchase_line_allocations pla
             JOIN purchase_lines pl ON pl.id = pla.purchase_line_id
             JOIN purchases p ON p.id = pl.purchase_id
             WHERE pl.product_id = {product_id}
               AND p.status IN ('MANUFACTURING', 'SENT', 'RECEIVING', 'CONFIRMED', 'PAID', 'PARTIALLY_PAID', 'OVERDUE')
             GROUP BY p.status"
        )
        .select_as()
        .await?;
        let return_rows: Vec<ProcessRow> = db::query!(
            "SELECT p.status, SUM(prla.allocated)::double precision AS quantity
             FROM purchase_return_line_allocations prla
             JOIN purchase_return_lines prl ON prl.id = prla.purchase_return_line_id
             JOIN purchase_lines pl ON pl.id = prl.purchase_line_id
             JOIN purchases p ON p.id = pl.purchase_id
             JOIN purchase_returns pr ON pr.id = prl.return_id
             WHERE pl.product_id = {product_id}
               AND pr.status <> 'CANCELLED'
               AND p.status IN ('MANUFACTURING', 'SENT', 'RECEIVING', 'CONFIRMED', 'PAID', 'PARTIALLY_PAID', 'OVERDUE')
             GROUP BY p.status"
        )
        .select_as()
        .await?;
        let sum_for = |rows: &[ProcessRow], statuses: &[&str]| -> f64 {
            rows.iter()
                .filter(|row| statuses.contains(&row.status.as_str()))
                .map(|row| row.quantity)
                .sum()
        };
        let confirmed_statuses = ["CONFIRMED", "PAID", "PARTIALLY_PAID", "OVERDUE"];
        let manufacturing =
            (sum_for(&purchase_rows, &["MANUFACTURING"]) - sum_for(&return_rows, &["MANUFACTURING"]))
                .max(0.0);
        let sent = (sum_for(&purchase_rows, &["SENT"]) - sum_for(&return_rows, &["SENT"])).max(0.0);
        let receiving =
            (sum_for(&purchase_rows, &["RECEIVING"]) - sum_for(&return_rows, &["RECEIVING"]))
                .max(0.0);
        let confirmed = (sum_for(&purchase_rows, &confirmed_statuses)
            - sum_for(&return_rows, &confirmed_statuses))
        .max(0.0);
        let returned: f64 = return_rows.iter().map(|row| row.quantity).sum::<f64>().abs();
        Ok(PurchaseProcesses {
            manufacturing,
            sent,
            receiving,
            confirmed,
            returned,
        })
    }
}
