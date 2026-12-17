use crate::features::finance::treasury::payment_methods::application::dto::response::payment_method_response::PaymentMethodResponse;
use crate::features::finance::treasury::payment_methods::domain::entity::payment_method::PaymentMethod;

pub struct PaymentMethodMapper;

impl PaymentMethodMapper {
    pub fn to_response(payment_method: &PaymentMethod, has_associated_records: bool) -> PaymentMethodResponse {
        PaymentMethodResponse {
            id: payment_method.id.value(),
            code: payment_method.code.clone(),
            name: payment_method.name.clone(),
            description: payment_method.description.clone(),
            is_active: payment_method.is_active,
            has_associated_records,
            created_at: payment_method.created_at.clone(),
            updated_at: payment_method.updated_at.clone(),
        }
    }
}
