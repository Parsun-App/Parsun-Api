use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::exceptions::StockError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WarehouseStock {
    id: Uuid,
    warehouse_id: Uuid,
    product_id: Uuid,
    quantity: Decimal,
    reserved: Decimal,
    minimum_stock: Decimal,
    last_movement_at: String,
    updated_at: String,
    touched: bool,
}

impl WarehouseStock {
    pub fn create(warehouse_id: Uuid, product_id: Uuid) -> Self {
        let zero = Decimal::from(0_i64);
        Self {
            id: Uuid::new_v4(),
            warehouse_id,
            product_id,
            quantity: zero.clone(),
            reserved: zero.clone(),
            minimum_stock: zero,
            last_movement_at: String::new(),
            updated_at: String::new(),
            touched: false,
        }
    }

    pub fn reconstitute(
        id: Uuid,
        warehouse_id: Uuid,
        product_id: Uuid,
        quantity: Decimal,
        reserved: Decimal,
        minimum_stock: Decimal,
        last_movement_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            warehouse_id,
            product_id,
            quantity,
            reserved,
            minimum_stock,
            last_movement_at,
            updated_at,
            touched: false,
        }
    }

    pub fn add_stock(&mut self, amount: Decimal) -> Result<(), StockError> {
        if amount <= Decimal::from(0_i64) {
            return Err(StockError::Validation("Amount to add must be positive".into()));
        }
        self.quantity = self.quantity.clone() + amount;
        self.touched = true;
        Ok(())
    }

    pub fn remove_stock(&mut self, amount: Decimal) -> Result<(), StockError> {
        if amount <= Decimal::from(0_i64) {
            return Err(StockError::Validation("Amount to remove must be positive".into()));
        }
        if self.quantity < amount {
            return Err(StockError::Validation(format!(
                "Insufficient stock: available={}, requested={}",
                self.quantity, amount
            )));
        }
        self.quantity = self.quantity.clone() - amount;
        self.touched = true;
        Ok(())
    }

    pub fn adjust_stock(&mut self, new_quantity: Decimal) -> Result<(), StockError> {
        if new_quantity < Decimal::from(0_i64) {
            return Err(StockError::Validation("Adjusted quantity cannot be negative".into()));
        }
        self.quantity = new_quantity;
        self.touched = true;
        Ok(())
    }

    pub fn set_minimum_stock(&mut self, minimum_stock: Decimal) -> Result<(), StockError> {
        if minimum_stock < Decimal::from(0_i64) {
            return Err(StockError::Validation("Minimum stock cannot be negative".into()));
        }
        self.minimum_stock = minimum_stock;
        self.updated_at = String::new();
        self.touched = false;
        Ok(())
    }

    pub fn available_quantity(&self) -> Decimal {
        self.quantity.clone() - self.reserved.clone()
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn warehouse_id(&self) -> Uuid {
        self.warehouse_id
    }
    pub fn product_id(&self) -> Uuid {
        self.product_id
    }
    pub fn quantity(&self) -> Decimal {
        self.quantity.clone()
    }
    pub fn reserved(&self) -> Decimal {
        self.reserved.clone()
    }
    pub fn minimum_stock(&self) -> Decimal {
        self.minimum_stock.clone()
    }
    pub fn last_movement_at(&self) -> &str {
        &self.last_movement_at
    }
    pub fn updated_at(&self) -> &str {
        &self.updated_at
    }
    pub fn touched(&self) -> bool {
        self.touched
    }
}
