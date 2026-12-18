use uuid::Uuid;

use crate::features::finance::treasury::payment_methods::domain::valueobjects::payment_method_id::PaymentMethodId;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

#[derive(Debug, Clone)]
pub struct PaymentMethod {
    pub id: PaymentMethodId,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl PaymentMethod {
    pub fn create(code: String, name: String, description: Option<String>) -> FinanceResult<Self> {
        Ok(Self {
            id: PaymentMethodId::generate(),
            code,
            name,
            description,
            is_active: true,
            created_at: String::new(),
            updated_at: String::new(),
        })
    }

    pub fn reconstitute(
        id: Uuid,
        code: String,
        name: String,
        description: Option<String>,
        is_active: bool,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id: PaymentMethodId::of(id),
            code,
            name,
            description,
            is_active,
            created_at,
            updated_at,
        }
    }

    pub fn update(&mut self, name: String, description: Option<String>, is_active: Option<bool>) -> FinanceResult<()> {
        Self::validate_name(&name)?;
        if let Some(description) = &description {
            if description.chars().count() > 500 {
                return Err(FinanceError::Validation(
                    "Description must be at most 500 characters".into(),
                ));
            }
        }
        self.name = name;
        self.description = description;
        if let Some(active) = is_active {
            self.is_active = active;
        }
        Ok(())
    }

    pub fn toggle_active(&mut self) {
        self.is_active = !self.is_active;
    }

    pub fn validate_name(name: &str) -> FinanceResult<()> {
        if name.trim().is_empty() {
            return Err(FinanceError::Validation("Name is required".into()));
        }
        if name.chars().count() > 100 {
            return Err(FinanceError::Validation("Name must be at most 100 characters".into()));
        }
        Ok(())
    }
}
