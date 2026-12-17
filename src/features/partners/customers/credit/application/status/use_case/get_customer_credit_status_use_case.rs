use uuid::Uuid;

use crate::features::partners::customers::credit::application::dto::response::credit_status_response::CreditStatusResponse;
use crate::features::partners::customers::credit::application::exceptions::credit_limit_exceeded_exception::CreditError;
use crate::features::partners::customers::credit::application::ports::r#out::credit_validation_gateway::CreditValidationGateway;

pub struct GetCustomerCreditStatusUseCase<R: CreditValidationGateway> {
    gateway: R,
}

impl<R: CreditValidationGateway> GetCustomerCreditStatusUseCase<R> {
    pub fn new(gateway: R) -> Self {
        Self { gateway }
    }

    pub async fn execute(&self, customer_id: Uuid) -> Result<CreditStatusResponse, CreditError> {
        self.gateway.get_credit_status(customer_id).await
    }
}
