use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct ActivityEvent {
    pub module: String,
    pub action: String,
    pub reference_type: String,
    pub reference_id: Uuid,
    pub reference_label: String,
}
