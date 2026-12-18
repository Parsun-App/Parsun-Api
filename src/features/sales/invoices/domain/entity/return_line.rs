use uuid::Uuid;

use super::return_line_allocation::ReturnLineAllocation;

#[derive(Debug, Clone, PartialEq)]
pub struct ReturnLine {
    invoice_line_id: Uuid,
    product_id: Uuid,
    quantity: f64,
    unit_price: f64,
    subtotal: f64,
    allocations: Vec<ReturnLineAllocation>,
}

impl ReturnLine {
    pub fn create(
        invoice_line_id: Uuid,
        product_id: Uuid,
        quantity: f64,
        unit_price: f64,
        subtotal: f64,
        allocations: Vec<ReturnLineAllocation>,
    ) -> Self {
        Self {
            invoice_line_id,
            product_id,
            quantity,
            unit_price,
            subtotal,
            allocations,
        }
    }

    pub fn invoice_line_id(&self) -> Uuid {
        self.invoice_line_id
    }
    pub fn product_id(&self) -> Uuid {
        self.product_id
    }
    pub fn quantity(&self) -> f64 {
        self.quantity
    }
    pub fn unit_price(&self) -> f64 {
        self.unit_price
    }
    pub fn subtotal(&self) -> f64 {
        self.subtotal
    }
    pub fn allocations(&self) -> &[ReturnLineAllocation] {
        &self.allocations
    }
}
