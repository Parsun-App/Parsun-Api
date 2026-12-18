use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct QuoteAllocation {
    id: Uuid,
    product_id: Uuid,
    warehouse_id: Uuid,
    warehouse_name: String,
    allocated_quantity: f64,
}

impl QuoteAllocation {
    pub fn create(product_id: Uuid, warehouse_id: Uuid, warehouse_name: String, allocated_quantity: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            product_id,
            warehouse_id,
            warehouse_name,
            allocated_quantity,
        }
    }

    pub fn reconstitute(
        id: Uuid,
        product_id: Uuid,
        warehouse_id: Uuid,
        warehouse_name: String,
        allocated_quantity: f64,
    ) -> Self {
        Self {
            id,
            product_id,
            warehouse_id,
            warehouse_name,
            allocated_quantity,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn product_id(&self) -> Uuid {
        self.product_id
    }
    pub fn warehouse_id(&self) -> Uuid {
        self.warehouse_id
    }
    pub fn warehouse_name(&self) -> &str {
        &self.warehouse_name
    }
    pub fn allocated_quantity(&self) -> f64 {
        self.allocated_quantity
    }
}
