use std::sync::OnceLock;

use serde_json::Value;
use tokio::sync::broadcast;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct NotificationEvent {
    pub destination: String,
    pub payload: Value,
}

static SENDER: OnceLock<broadcast::Sender<NotificationEvent>> = OnceLock::new();

fn sender() -> &'static broadcast::Sender<NotificationEvent> {
    SENDER.get_or_init(|| broadcast::channel(512).0)
}

pub fn subscribe() -> broadcast::Receiver<NotificationEvent> {
    sender().subscribe()
}

pub fn publish(destination: impl Into<String>, payload: Value) {
    let _ = sender().send(NotificationEvent {
        destination: destination.into(),
        payload,
    });
}

pub fn user_destination(user_id: Uuid) -> String {
    format!("/topic/notifications/user/{user_id}")
}

pub fn customer_destination(customer_id: Uuid) -> String {
    format!("/topic/notifications/customer/{customer_id}")
}

#[allow(clippy::too_many_arguments)]
pub fn notification_payload(
    id: Uuid,
    kind: &str,
    title: &str,
    message: &str,
    reference_type: Option<&str>,
    reference_id: Option<Uuid>,
    is_read: bool,
    created_at: &str,
    read_at: Option<&str>,
) -> Value {
    serde_json::json!({
        "id": id.to_string(),
        "type": kind,
        "title": title,
        "message": message,
        "referenceType": reference_type,
        "referenceId": reference_id.map(|id| id.to_string()),
        "isRead": is_read,
        "createdAt": created_at,
        "readAt": read_at,
    })
}
