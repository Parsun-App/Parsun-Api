use uuid::Uuid;

use crate::features::procurement::purchases::returns::domain::entity::purchase_return::PurchaseReturn;
use crate::features::procurement::purchases::returns::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;

#[derive(Debug, Clone)]
pub struct ReturnStockAllocation {
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub quantity: f64,
}

#[derive(Debug, Clone)]
pub struct ReturnStockCommand {
    pub return_id: Uuid,
    pub return_number: String,
    pub user_name: String,
    pub allocations: Vec<ReturnStockAllocation>,
}

impl ReturnStockCommand {
    pub fn from(purchase_return: &PurchaseReturn, user_name: &str) -> Self {
        let mut allocations = Vec::new();
        for line in purchase_return.lines() {
            for allocation in line.allocations() {
                if allocation.allocated() > 0.0 {
                    allocations.push(ReturnStockAllocation {
                        warehouse_id: allocation.warehouse_id(),
                        product_id: line.product_id(),
                        quantity: allocation.allocated(),
                    });
                }
            }
        }
        Self {
            return_id: purchase_return.id().value(),
            return_number: purchase_return.return_number().value().to_owned(),
            user_name: user_name.to_owned(),
            allocations,
        }
    }
}

#[allow(async_fn_in_trait)]
pub trait PurchaseReturnInventoryGateway {
    async fn deduct_stock(&self, command: &ReturnStockCommand) -> Result<(), PurchaseReturnError>;
    async fn restore_stock(&self, command: &ReturnStockCommand) -> Result<(), PurchaseReturnError>;
}
