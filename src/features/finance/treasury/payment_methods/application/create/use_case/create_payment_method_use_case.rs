use crate::features::finance::treasury::payment_methods::application::create::request::create_payment_method_request::CreatePaymentMethodRequest;
use crate::features::finance::treasury::payment_methods::application::dto::response::payment_method_response::PaymentMethodResponse;
use crate::features::finance::treasury::payment_methods::application::mappers::payment_method_mapper::PaymentMethodMapper;
use crate::features::finance::treasury::payment_methods::domain::entity::payment_method::PaymentMethod;
use crate::features::finance::treasury::payment_methods::domain::repository::payment_method_repository::PaymentMethodRepository;
use crate::features::finance::treasury::payment_methods::infrastructure::persistence::adapters::PaymentMethodRepositoryAdapter;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

pub struct CreatePaymentMethodUseCase;

impl CreatePaymentMethodUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, request: CreatePaymentMethodRequest) -> FinanceResult<PaymentMethodResponse> {
        let name = request.name.unwrap_or_default();
        PaymentMethod::validate_name(&name)?;
        let description = request.description;
        if let Some(description) = &description {
            if description.chars().count() > 500 {
                return Err(FinanceError::Validation(
                    "Description must be at most 500 characters".into(),
                ));
            }
        }
        let repository = PaymentMethodRepositoryAdapter::new();
        let max = repository.find_max_code_number().await?.unwrap_or(0);
        let code = format!("PM-{:04}", max + 1);
        let payment_method = PaymentMethod::create(code, name, description)?;
        let saved = repository.save(&payment_method).await?;
        Ok(PaymentMethodMapper::to_response(&saved, false))
    }
}
