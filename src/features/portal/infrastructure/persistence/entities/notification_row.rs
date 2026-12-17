use laravel::db;
use uuid::Uuid;

#[derive(Debug, db::FromRow)]
pub struct NotificationRow {
    pub id: Uuid,
    pub kind: String,
    pub title: String,
    pub message: String,
    pub title_key: Option<String>,
    pub message_key: Option<String>,
    #[db(json)]
    pub message_arguments: Option<Vec<String>>,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub is_read: bool,
    pub created_at: String,
    pub read_at: Option<String>,
}
