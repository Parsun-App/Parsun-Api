use uuid::Uuid;

use crate::features::partners::customers::credit::application::dto::response::credit_status_response::CreditStatusResponse;
use crate::features::partners::customers::credit::application::dto::response::overdue_invoice_response::OverdueInvoiceResponse;
use crate::features::partners::customers::credit::application::exceptions::credit_limit_exceeded_exception::CreditError;

#[allow(async_fn_in_trait)]
pub trait CreditValidationGateway {
    async fn get_credit_status(&self, customer_id: Uuid) -> Result<CreditStatusResponse, CreditError>;
    async fn find_all_overdue_invoices(&self) -> Result<Vec<OverdueInvoiceResponse>, CreditError>;
}
