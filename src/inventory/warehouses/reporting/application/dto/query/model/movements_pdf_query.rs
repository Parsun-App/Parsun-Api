use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct MovementsPdfQuery {
    pub warehouse_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub movement_type: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}
