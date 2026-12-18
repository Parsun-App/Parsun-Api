use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct PurchaseReturnLineAllocation {
    id: Uuid,
    warehouse_id: Uuid,
    allocated: f64,
}

impl PurchaseReturnLineAllocation {
    pub fn create(warehouse_id: Uuid, allocated: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            warehouse_id,
            allocated,
        }
    }

    pub fn reconstitute(id: Uuid, warehouse_id: Uuid, allocated: f64) -> Self {
        Self {
            id,
            warehouse_id,
            allocated,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn warehouse_id(&self) -> Uuid {
        self.warehouse_id
    }
    pub fn allocated(&self) -> f64 {
        self.allocated
    }
}
