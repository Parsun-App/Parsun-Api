use uuid::Uuid;

use super::postgres_portal_repository::PostgresPortalRepository;
use crate::features::portal::application::domain::entity::Invoice;
use crate::features::portal::application::domain::repository::InvoiceRepository;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::repositories::invoice_queries;

impl InvoiceRepository for PostgresPortalRepository {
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
    ) -> Result<(Vec<Invoice>, i64), PortalError> {
        invoice_queries::list_invoices(
            customer_id,
            date_from,
            date_to,
            statuses,
            return_status,
            product_id,
            category_id,
            search,
            order_by,
            order_dir,
            page,
            size,
        )
        .await
    }

    async fn list_invoices_for_dashboard(
        &self,
        customer_id: Uuid,
        statuses: &[String],
    ) -> Result<Vec<Invoice>, PortalError> {
        invoice_queries::list_invoices_for_dashboard(customer_id, statuses).await
    }

    async fn find_invoice_by_id(&self, id: Uuid) -> Result<Option<Invoice>, PortalError> {
        invoice_queries::find_invoice_by_id(id).await
    }
}
