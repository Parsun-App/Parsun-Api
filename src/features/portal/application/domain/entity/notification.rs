use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Notification {
    pub id: Uuid,
    pub kind: String,
    pub title: String,
    pub message: String,
    pub title_key: Option<String>,
    pub message_key: Option<String>,
    pub message_arguments: Vec<String>,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub is_read: bool,
    pub created_at: String,
    pub read_at: Option<String>,
}
