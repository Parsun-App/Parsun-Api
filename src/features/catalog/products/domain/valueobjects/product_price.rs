use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductPrice {
    id: Option<Uuid>,
    price_type_id: Uuid,
    price: Decimal,
    profit_margin: Option<Decimal>,
}

impl ProductPrice {
    pub fn create(
        price_type_id: Option<Uuid>,
        price: Option<Decimal>,
        profit_margin: Option<Decimal>,
    ) -> Result<Self, ProductError> {
        let price_type_id = price_type_id
            .ok_or_else(|| ProductError::Validation("Price type ID is required".into()))?;
        let price = price.ok_or_else(|| ProductError::Validation("Price is required".into()))?;
        Self::validate_price(price.clone())?;
        Self::validate_margin(profit_margin.as_ref())?;
        Ok(Self {
            id: None,
            price_type_id,
            price,
            profit_margin,
        })
    }

    pub fn reconstitute(
        id: Uuid,
        price_type_id: Uuid,
        price: Decimal,
        profit_margin: Option<Decimal>,
    ) -> Self {
        Self {
            id: Some(id),
            price_type_id,
            price,
            profit_margin,
        }
    }

    fn validate_price(price: Decimal) -> Result<(), ProductError> {
        if price < Decimal::from(0) {
            return Err(ProductError::Validation("Price cannot be negative".into()));
        }
        Ok(())
    }

    fn validate_margin(margin: Option<&Decimal>) -> Result<(), ProductError> {
        if let Some(value) = margin {
            if *value < Decimal::from(0) || *value > Decimal::from(100) {
                return Err(ProductError::Validation(
                    "Profit margin must be between 0 and 100".into(),
                ));
            }
        }
        Ok(())
    }

    pub fn id(&self) -> Option<Uuid> {
        self.id
    }
    pub fn price_type_id(&self) -> Uuid {
        self.price_type_id
    }
    pub fn price(&self) -> &Decimal {
        &self.price
    }
    pub fn profit_margin(&self) -> Option<&Decimal> {
        self.profit_margin.as_ref()
    }
}
