use laravel::event::dispatch;
use uuid::Uuid;

use crate::features::platform::notifications::domain::events::admin_notification_requested::AdminNotificationRequested;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::shared::infrastructure::i18n::translator::{text_args_for, text_for};

pub struct NotificationService;

impl NotificationService {
    pub fn payment_pending() -> (&'static str, &'static str, &'static str) {
        (
            "PAYMENT_PENDING_APPROVAL",
            "Pago pendiente de aprobación",
            "Un cliente registró un pago pendiente de aprobación",
        )
    }

    pub fn advance_pending() -> (&'static str, &'static str, &'static str) {
        (
            "PAYMENT_PENDING_APPROVAL",
            "Anticipo pendiente de aprobación",
            "Un cliente registró un anticipo pendiente de aprobación",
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

    pub fn order_cancelled() -> (&'static str, &'static str, &'static str) {
        (
            "ORDER_CANCELLED",
            "notifications.order_cancelled.title",
            "notifications.order_cancelled.message",
        )
    }

    pub fn quote_cancelled() -> (&'static str, &'static str, &'static str) {
        (
            "QUOTE_CANCELLED",
            "notifications.quote_cancelled.title",
            "notifications.quote_cancelled.message",
        )
    }

    pub async fn notify_admins(
        kind: &str,
        title: &str,
        message: &str,
        reference_type: &str,
        reference_id: Uuid,
    ) -> Result<(), PortalError> {
        Self::dispatch_admin_notification(
            kind,
            title,
            message,
            None,
            None,
            Vec::new(),
            reference_type,
            reference_id,
        )
        .await
    }

    pub async fn notify_admins_with_keys(
        kind: &str,
        title_key: &str,
        message_key: &str,
        message_arguments: Vec<String>,
        reference_type: &str,
        reference_id: Uuid,
    ) -> Result<(), PortalError> {
        let title = text_for("es", title_key);
        let message = text_args_for("es", message_key, &message_arguments);
        Self::dispatch_admin_notification(
            kind,
            &title,
            &message,
            Some(title_key),
            Some(message_key),
            message_arguments,
            reference_type,
            reference_id,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn dispatch_admin_notification(
        kind: &str,
        title: &str,
        message: &str,
        title_key: Option<&str>,
        message_key: Option<&str>,
        message_arguments: Vec<String>,
        reference_type: &str,
        reference_id: Uuid,
    ) -> Result<(), PortalError> {
        dispatch(AdminNotificationRequested {
            kind: kind.to_owned(),
            title: title.to_owned(),
            message: message.to_owned(),
            title_key: title_key.map(str::to_owned),
            message_key: message_key.map(str::to_owned),
            message_arguments,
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
