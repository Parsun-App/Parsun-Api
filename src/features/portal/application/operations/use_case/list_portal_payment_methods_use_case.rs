use crate::features::portal::application::domain::repository::PortalRepository;
use crate::features::portal::application::dto::response::PaymentMethodResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::customer_response_mapper::CustomerResponseMapper;

pub struct ListPortalPaymentMethodsUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> ListPortalPaymentMethodsUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self) -> Result<Vec<PaymentMethodResponse>, PortalError> {
        let methods = self.repository.list_payment_methods().await?;
        Ok(methods.iter().map(CustomerResponseMapper::to_payment_method).collect())
    }
}
