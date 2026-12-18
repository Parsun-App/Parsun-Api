use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::valueobjects::purchase_line_allocation_id::PurchaseLineAllocationId;

#[derive(Debug, Clone)]
pub struct PurchaseLineAllocation {
    id: PurchaseLineAllocationId,
    warehouse_id: Uuid,
    quantity: f64,
}

impl PurchaseLineAllocation {
    pub fn create(warehouse_id: Uuid, quantity: f64) -> Result<Self, PurchaseError> {
        if quantity <= 0.0 {
            return Err(PurchaseError::Validation(
                "Allocation quantity must be greater than zero".into(),
            ));
        }
        Ok(Self {
            id: PurchaseLineAllocationId::generate(),
            warehouse_id,
            quantity,
        })
    }

    pub fn reconstitute(id: PurchaseLineAllocationId, warehouse_id: Uuid, quantity: f64) -> Self {
        Self {
            id,
            warehouse_id,
            quantity,
        }
    }

    pub fn id(&self) -> PurchaseLineAllocationId {
        self.id
    }

    pub fn warehouse_id(&self) -> Uuid {
        self.warehouse_id
    }

    pub fn quantity(&self) -> f64 {
        self.quantity
    }
}
