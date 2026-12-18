use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct OrderLineAllocation {
    id: Uuid,
    warehouse_id: Uuid,
    warehouse_code: Option<String>,
    warehouse_name: Option<String>,
    allocated: f64,
    available_stock: f64,
}

impl OrderLineAllocation {
    pub fn create(warehouse_id: Uuid, allocated: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            warehouse_id,
            warehouse_code: None,
            warehouse_name: None,
            allocated,
            available_stock: 0.0,
        }
    }

    pub fn reconstitute(
        id: Uuid,
        warehouse_id: Uuid,
        warehouse_code: Option<String>,
        warehouse_name: Option<String>,
        allocated: f64,
        available_stock: f64,
    ) -> Self {
        Self {
            id,
            warehouse_id,
            warehouse_code,
            warehouse_name,
            allocated,
            available_stock,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn warehouse_id(&self) -> Uuid {
        self.warehouse_id
    }
    pub fn warehouse_code(&self) -> Option<&str> {
        self.warehouse_code.as_deref()
    }
    pub fn warehouse_name(&self) -> Option<&str> {
        self.warehouse_name.as_deref()
    }
    pub fn allocated(&self) -> f64 {
        self.allocated
    }
    pub fn available_stock(&self) -> f64 {
        self.available_stock
    }
}
