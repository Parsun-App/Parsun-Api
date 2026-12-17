use laravel::db;
use uuid::Uuid;

use crate::features::procurement::purchases::returns::application::ports::out::purchase_return_inventory_gateway::{
    PurchaseReturnInventoryGateway, ReturnStockCommand,
};
use crate::features::procurement::purchases::returns::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;

#[derive(Clone, Default)]
pub struct LocalPurchaseReturnInventoryGateway;

impl LocalPurchaseReturnInventoryGateway {
    pub fn new() -> Self {
        Self
    }

    async fn mutate(&self, command: &ReturnStockCommand, deducting: bool) -> Result<(), PurchaseReturnError> {
        let movement_type = if deducting {
            "PURCHASE_RETURN_EXIT"
        } else {
            "CANCEL_ENTRY"
        };
        let notes = if deducting {
            format!("Purchase return: {}", command.return_number)
        } else {
            format!(
                "Purchase return deleted: {} by {}",
                command.return_number, command.user_name
            )
        };
        for allocation in &command.allocations {
            let warehouse_id = allocation.warehouse_id;
            let product_id = allocation.product_id;
            let quantity_text = format!("{}", allocation.quantity);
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
            if deducting && !existed {
                return Err(PurchaseReturnError::InvalidState(format!(
                    "Stock not found for warehouse={warehouse_id} product={product_id}"
                )));
            }
            let previous = existing.map(|row| row.quantity).unwrap_or(0.0);
            let new_quantity = if deducting {
                previous - allocation.quantity
            } else {
                previous + allocation.quantity
            };
            if new_quantity < 0.0 {
                return Err(PurchaseReturnError::InvalidState(format!(
                    "Insufficient stock for warehouse={warehouse_id} product={product_id}"
                )));
            }
            let new_quantity_text = format!("{new_quantity}");
            let previous_text = format!("{previous}");
            if existed {
                db::query!(
                    "UPDATE warehouse_stock
                     SET quantity = {new_quantity_text}::text::numeric,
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
                     VALUES ({stock_id}, {warehouse_id}, {product_id},
                             {new_quantity_text}::text::numeric, 0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP,
                             0, '92000000-0000-0000-0000-000000000001')"
                )
                .insert()
                .await?;
            }
            let movement_id = Uuid::new_v4();
            let movement_type_value = movement_type.to_owned();
            let notes_value = notes.clone();
            let return_id = command.return_id;
            let return_number = command.return_number.clone();
            db::query!(
                "INSERT INTO stock_movements
                 (id, warehouse_id, product_id, movement_type, quantity, previous_stock, new_stock,
                  reference_type, reference_id, reference_number, notes, created_at, company_id)
                 VALUES ({movement_id}, {warehouse_id}, {product_id}, {movement_type_value},
                         {quantity_text}::text::numeric, {previous_text}::text::numeric,
                         {new_quantity_text}::text::numeric, 'PURCHASE_RETURN',
                         {return_id}, {return_number}, {notes_value}, CURRENT_TIMESTAMP,
                         '92000000-0000-0000-0000-000000000001')"
            )
            .insert()
            .await?;
        }
        Ok(())
    }
}

impl PurchaseReturnInventoryGateway for LocalPurchaseReturnInventoryGateway {
    async fn deduct_stock(&self, command: &ReturnStockCommand) -> Result<(), PurchaseReturnError> {
        self.mutate(command, true).await
    }

    async fn restore_stock(&self, command: &ReturnStockCommand) -> Result<(), PurchaseReturnError> {
        self.mutate(command, false).await
    }
}
