use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
#[error("Warehouse {0} has associated records and cannot be deleted")]
pub struct WarehouseHasAssociatedRecordsException(pub Uuid);
