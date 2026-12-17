use crate::features::partners::customers::credit::application::dto::response::overdue_invoice_response::OverdueInvoiceResponse;
use crate::features::partners::customers::credit::application::exceptions::credit_limit_exceeded_exception::CreditError;
use crate::features::partners::customers::credit::application::ports::r#out::credit_validation_gateway::CreditValidationGateway;

pub struct GetOverdueInvoicesUseCase<R: CreditValidationGateway> {
    gateway: R,
}

impl<R: CreditValidationGateway> GetOverdueInvoicesUseCase<R> {
    pub fn new(gateway: R) -> Self {
        Self { gateway }
    }

    pub async fn execute(&self) -> Result<Vec<OverdueInvoiceResponse>, CreditError> {
        self.gateway.find_all_overdue_invoices().await
    }
}
