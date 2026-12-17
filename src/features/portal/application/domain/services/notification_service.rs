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
        ("QUOTE_CREATED", "Nueva cotización", "Un cliente creó una cotización")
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
}
