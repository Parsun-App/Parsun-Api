use laravel::event::Event;
use uuid::Uuid;

#[derive(Event)]
pub struct AdminNotificationRequested {
    pub kind: String,
    pub title: String,
    pub message: String,
    pub title_key: Option<String>,
    pub message_key: Option<String>,
    pub message_arguments: Vec<String>,
    pub reference_type: String,
    pub reference_id: Uuid,
}
