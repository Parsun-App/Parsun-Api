use laravel::db;
use uuid::Uuid;

use crate::features::procurement::purchases::application::ports::out::inventory_gateway::{
    InventoryGateway, PurchaseStockCommand,
};
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[derive(Clone, Default)]
pub struct WarehouseInventoryAdapter;

impl WarehouseInventoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

fn num(value: f64) -> String {
    format!("{value}")
}

impl WarehouseInventoryAdapter {
    async fn mutate(
        &self,
        command: &PurchaseStockCommand,
        adding: bool,
        movement_type: &str,
        notes: &str,
    ) -> Result<(), PurchaseError> {
        for allocation in &command.allocations {
            let warehouse_id = allocation.warehouse_id;
            let product_id = allocation.product_id;
            let quantity_value = num(allocation.quantity);
            #[derive(Debug, db::FromRow)]
            struct StockRow {
                quantity: f64,
            }
            let existing: Option<StockRow> = db::query!(
                "SELECT quantity::double precision AS quantity
                 FROM warehouse_stock
                 WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}"
            )
            .select_one_as()
            .await?;
            let existed = existing.is_some();
            let previous = existing.map(|row| row.quantity).unwrap_or(0.0);
            let new_quantity = if adding {
                previous + allocation.quantity
            } else {
                previous - allocation.quantity
            };
            if !adding && !existed {
                return Err(PurchaseError::InvalidState(format!(
                    "Product {product_id} has no stock record in warehouse {warehouse_id}"
                )));
            }
            if new_quantity < 0.0 {
                return Err(PurchaseError::InvalidState(format!(
                    "Insufficient stock for product {product_id} in warehouse {warehouse_id}"
                )));
            }
            let new_quantity_value = num(new_quantity);
            if existed {
                db::query!(
                    "UPDATE warehouse_stock
                     SET quantity = {new_quantity_value}::text::numeric,
                         last_movement_at = CURRENT_TIMESTAMP,
                         updated_at = CURRENT_TIMESTAMP
                     WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}"
                )
                .update()
                .await?;
            } else {
                let stock_id = Uuid::new_v4();
                db::query!(
                    "INSERT INTO warehouse_stock
                     (id, warehouse_id, product_id, quantity, reserved, last_movement_at, updated_at, minimum_stock, company_id)
                     VALUES ({stock_id}, {warehouse_id}, {product_id}, {new_quantity_value}::text::numeric,
                             0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 0, '92000000-0000-0000-0000-000000000001')"
                )
                .insert()
                .await?;
            }
            let movement_id = Uuid::new_v4();
            let movement_type = movement_type.to_owned();
            let previous_value = num(previous);
            let notes = notes.to_owned();
            let purchase_id = command.purchase_id;
            let purchase_number = command.purchase_number.clone();
            db::query!(
                "INSERT INTO stock_movements
                 (id, warehouse_id, product_id, movement_type, quantity, previous_stock, new_stock,
                  reference_type, reference_id, reference_number, notes, created_at, company_id)
                 VALUES ({movement_id}, {warehouse_id}, {product_id}, {movement_type},
                         {quantity_value}::text::numeric, {previous_value}::text::numeric,
                         {new_quantity_value}::text::numeric, 'PURCHASE',
                         {purchase_id}, {purchase_number}, {notes}, CURRENT_TIMESTAMP,
                         '92000000-0000-0000-0000-000000000001')"
            )
            .insert()
            .await?;
        }
        Ok(())
    }
}

impl InventoryGateway for WarehouseInventoryAdapter {
    async fn receive(&self, command: &PurchaseStockCommand) -> Result<(), PurchaseError> {
        self.mutate(command, true, "ENTRY", "Compra confirmada").await
    }

    async fn reverse_receipt(&self, command: &PurchaseStockCommand) -> Result<(), PurchaseError> {
        self.mutate(command, false, "CANCEL_ENTRY", "Compra cancelada")
            .await
    }
}
