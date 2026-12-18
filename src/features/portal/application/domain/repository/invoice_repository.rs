use uuid::Uuid;

use crate::features::portal::application::domain::entity::Invoice;
use crate::features::portal::application::exceptions::portal_exception::PortalError;

#[allow(async_fn_in_trait)]
pub trait InvoiceRepository {
    async fn list_invoices(
        &self,
        customer_id: Uuid,
        date_from: Option<&str>,
        date_to: Option<&str>,
        statuses: &[String],
        return_status: Option<&[String]>,
        product_id: Option<Uuid>,
        category_id: Option<Uuid>,
        search: Option<&str>,
        order_by: Option<&str>,
        order_dir: Option<&str>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<Invoice>, i64), PortalError>;
    async fn list_invoices_for_dashboard(
        &self,
        customer_id: Uuid,
        statuses: &[String],
    ) -> Result<Vec<Invoice>, PortalError>;
    async fn find_invoice_by_id(&self, id: Uuid) -> Result<Option<Invoice>, PortalError>;
}
