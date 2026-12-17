use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductComponent {
    id: Uuid,
    parent_product_id: Uuid,
    component_product_id: Uuid,
    quantity: Decimal,
}

impl ProductComponent {
    pub fn new(
        id: Uuid,
        parent_product_id: Uuid,
        component_product_id: Option<Uuid>,
        quantity: Option<Decimal>,
    ) -> Result<Self, ProductError> {
        let component_product_id = component_product_id
            .ok_or_else(|| ProductError::Validation("Component product ID is required".into()))?;
        let quantity =
            quantity.ok_or_else(|| ProductError::Validation("Component quantity is required".into()))?;
        let minimum = "0.0001".parse::<Decimal>().unwrap_or_default();
        if quantity < minimum {
            return Err(ProductError::Validation(
                "Component quantity must be greater than zero".into(),
            ));
        }
        Ok(Self {
            id,
            parent_product_id,
            component_product_id,
            quantity,
        })
    }

    pub fn reconstitute(
        id: Uuid,
        parent_product_id: Uuid,
        component_product_id: Uuid,
        quantity: Decimal,
    ) -> Self {
        Self {
            id,
            parent_product_id,
            component_product_id,
            quantity,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn parent_product_id(&self) -> Uuid {
        self.parent_product_id
    }
    pub fn component_product_id(&self) -> Uuid {
        self.component_product_id
    }
    pub fn quantity(&self) -> &Decimal {
        &self.quantity
    }
}
