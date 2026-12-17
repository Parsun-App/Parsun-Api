use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct WarehouseDirectoryEntry {
    pub id: Uuid,
    pub name: String,
    pub address: Option<String>,
}
