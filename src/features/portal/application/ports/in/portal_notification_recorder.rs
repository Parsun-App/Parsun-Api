use uuid::Uuid;

use crate::features::portal::application::exceptions::portal_exception::PortalError;

#[allow(async_fn_in_trait)]
pub trait PortalNotificationRecorder {
    async fn notify_admins_payment_pending(
        &self,
        payment_id: Uuid,
        customer_name: &str,
        amount: &str,
    ) -> Result<(), PortalError>;
    async fn notify_admins_order_created(&self, order_id: Uuid, customer_name: &str) -> Result<(), PortalError>;
    async fn notify_admins_quote_created(&self, quote_id: Uuid, customer_name: &str) -> Result<(), PortalError>;
}
