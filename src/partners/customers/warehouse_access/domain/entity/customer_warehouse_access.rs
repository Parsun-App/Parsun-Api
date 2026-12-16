use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomerWarehouseAccess {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub warehouse_id: Uuid,
    pub granted_at: String,
    pub granted_by: Uuid,
}

impl CustomerWarehouseAccess {
    pub fn create(
        customer_id: Uuid,
        warehouse_id: Uuid,
        granted_by: Uuid,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            customer_id,
            warehouse_id,
            granted_at: String::new(),
            granted_by,
        }
    }

    pub fn reconstitute(
        id: Uuid,
        customer_id: Uuid,
        warehouse_id: Uuid,
        granted_at: String,
        granted_by: Uuid,
    ) -> Self {
        Self {
            id,
            customer_id,
            warehouse_id,
            granted_at,
            granted_by,
        }
    }
}
