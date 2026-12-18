use uuid::Uuid;

use crate::features::finance::treasury::payment_methods::domain::entity::payment_method::PaymentMethod;
use crate::features::finance::treasury::shared::error::FinanceResult;

#[derive(Debug, laravel::db::FromRow)]
pub struct PaymentMethodEntity {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl PaymentMethodEntity {
    pub fn into_domain(self) -> PaymentMethod {
        PaymentMethod::reconstitute(
            self.id,
            self.code,
            self.name,
            self.description,
            self.is_active,
            self.created_at,
            self.updated_at,
        )
    }

    pub fn from_domain(value: &PaymentMethod) -> Self {
        Self {
            id: value.id.value(),
            code: value.code.clone(),
            name: value.name.clone(),
            description: value.description.clone(),
            is_active: value.is_active,
            created_at: value.created_at.clone(),
            updated_at: value.updated_at.clone(),
        }
    }

    pub fn ok_or_infrastructure(value: Option<Self>) -> FinanceResult<Self> {
        value.ok_or_else(|| {
            crate::features::finance::treasury::shared::error::FinanceError::Infrastructure(
                "Unable to save payment method".into(),
            )
        })
    }
}
