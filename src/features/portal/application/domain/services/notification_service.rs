use laravel::event::dispatch;
use uuid::Uuid;

use crate::features::platform::notifications::domain::events::admin_notification_requested::AdminNotificationRequested;
use crate::features::portal::application::exceptions::portal_exception::PortalError;

pub struct NotificationService;

impl NotificationService {
    pub fn payment_pending() -> (&'static str, &'static str, &'static str) {
        (
            "PAYMENT_PENDING_APPROVAL",
            "Pago pendiente de aprobación",
            "Un cliente registró un pago pendiente de aprobación",
        )
    }

    pub fn order_created() -> (&'static str, &'static str, &'static str) {
        ("ORDER_CREATED", "Nuevo pedido", "Un cliente creó un pedido")
    }

    pub fn quote_created() -> (&'static str, &'static str, &'static str) {
        (
            "QUOTE_CREATED",
            "Nuevo presupuesto",
            "Un cliente creó un presupuesto",
        )
    }

    pub async fn notify_admins(
        kind: &str,
        title: &str,
        message: &str,
        reference_type: &str,
        reference_id: Uuid,
    ) -> Result<(), PortalError> {
        dispatch(AdminNotificationRequested {
            kind: kind.to_owned(),
            title: title.to_owned(),
            message: message.to_owned(),
            reference_type: reference_type.to_owned(),
            reference_id,
        })
        .await
        .map_err(|error| PortalError::Infrastructure(error.to_string()))
    }

    pub async fn notify_customer(
        customer_id: Uuid,
        kind: &str,
        reference_type: &str,
        reference_id: Uuid,
        arguments: Vec<String>,
    ) -> laravel::Result<()> {
        let key = format!("notifications.{}", kind.to_ascii_lowercase());
        let title_key = format!("{key}.title");
        let message_key = format!("{key}.message");
        let notification =
            crate::features::portal::infrastructure::persistence::repositories::notification_queries::create_customer_notification(
                customer_id,
                kind,
                &title_key,
                &message_key,
                &arguments,
                reference_type,
                reference_id,
            )
            .await?;
        if let Some(notification) = notification {
            let response =
                crate::features::portal::application::mappers::customer_response_mapper::CustomerResponseMapper::to_notification(
                    &notification,
                );
            if let Ok(payload) = serde_json::to_value(response) {
                crate::features::platform::notifications::infrastructure::messaging::notification_broadcaster::publish(
                    crate::features::platform::notifications::infrastructure::messaging::notification_broadcaster::customer_destination(
                        customer_id,
                    ),
                    payload,
                );
            }
        }
        Ok(())
    }
}
