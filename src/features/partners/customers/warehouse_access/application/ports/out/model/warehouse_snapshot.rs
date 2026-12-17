use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WarehouseSnapshot {
    pub id: Uuid,
    pub name: String,
}
