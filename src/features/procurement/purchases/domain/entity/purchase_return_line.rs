use uuid::Uuid;

use crate::features::procurement::purchases::domain::entity::purchase_return_line_allocation::PurchaseReturnLineAllocation;
use crate::features::procurement::purchases::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;

#[derive(Debug, Clone)]
pub struct PurchaseReturnLine {
    purchase_line_id: Uuid,
    product_id: Uuid,
    quantity: f64,
    unit_cost: f64,
    subtotal: f64,
    allocations: Vec<PurchaseReturnLineAllocation>,
}

impl PurchaseReturnLine {
    pub fn create(
        purchase_line_id: Uuid,
        product_id: Uuid,
        quantity: f64,
        unit_cost: f64,
        subtotal: f64,
        allocations: Vec<PurchaseReturnLineAllocation>,
    ) -> Result<Self, PurchaseReturnError> {
        if quantity <= 0.0 {
            return Err(PurchaseReturnError::Validation(
                "Quantity must be greater than zero".into(),
            ));
        }
        if unit_cost < 0.0 {
            return Err(PurchaseReturnError::Validation(
                "Unit cost must be greater than or equal to zero".into(),
            ));
        }
        Ok(Self {
            purchase_line_id,
            product_id,
            quantity,
            unit_cost,
            subtotal,
            allocations,
        })
    }

    pub fn reconstitute(
        purchase_line_id: Uuid,
        product_id: Uuid,
        quantity: f64,
        unit_cost: f64,
        subtotal: f64,
        allocations: Vec<PurchaseReturnLineAllocation>,
    ) -> Self {
        Self {
            purchase_line_id,
            product_id,
            quantity,
            unit_cost,
            subtotal,
            allocations,
        }
    }

    pub fn allocated_total(&self) -> f64 {
        self.allocations.iter().map(|a| a.allocated()).sum()
    }

    pub fn purchase_line_id(&self) -> Uuid {
        self.purchase_line_id
    }
    pub fn product_id(&self) -> Uuid {
        self.product_id
    }
    pub fn quantity(&self) -> f64 {
        self.quantity
    }
    pub fn unit_cost(&self) -> f64 {
        self.unit_cost
    }
    pub fn subtotal(&self) -> f64 {
        self.subtotal
    }
    pub fn allocations(&self) -> &[PurchaseReturnLineAllocation] {
        &self.allocations
    }
}
