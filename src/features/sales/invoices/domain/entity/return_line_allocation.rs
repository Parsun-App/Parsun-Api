use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct ReturnLineAllocation {
    id: Uuid,
    warehouse_id: Uuid,
    warehouse_name: String,
    allocated: f64,
}

impl ReturnLineAllocation {
    pub fn create(warehouse_id: Uuid, allocated: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            warehouse_id,
            warehouse_name: String::new(),
            allocated,
        }
    }

    pub fn reconstitute(id: Uuid, warehouse_id: Uuid, warehouse_name: String, allocated: f64) -> Self {
        Self {
            id,
            warehouse_id,
            warehouse_name,
            allocated,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn warehouse_id(&self) -> Uuid {
        self.warehouse_id
    }
    pub fn warehouse_name(&self) -> &str {
        &self.warehouse_name
    }
    pub fn allocated(&self) -> f64 {
        self.allocated
    }
}
