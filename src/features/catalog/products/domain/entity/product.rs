use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::entity::product_component::ProductComponent;
use crate::features::catalog::products::domain::valueobjects::lot_type::LotType;
use crate::features::catalog::products::domain::valueobjects::product_price::ProductPrice;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product {
    id: Uuid,
    code: String,
    name: String,
    description: Option<String>,
    category_id: Uuid,
    composite: bool,
    base_unit: String,
    sell_by_lot: bool,
    lot_type: Option<String>,
    units_per_lot: Option<i32>,
    active: bool,
    photo: Option<String>,
    purchase_price: Option<Decimal>,
    components: Vec<ProductComponent>,
    product_prices: Vec<ProductPrice>,
    created_at: String,
    updated_at: String,
}

impl Product {
    pub fn create(
        code: Option<&str>,
        name: Option<&str>,
        description: Option<&str>,
        category_id: Option<Uuid>,
        composite: bool,
        base_unit: Option<&str>,
        sell_by_lot: bool,
        lot_type: Option<&str>,
        units_per_lot: Option<i32>,
        purchase_price: Option<Decimal>,
    ) -> Result<Self, ProductError> {
        let code = Self::validate_code(code)?;
        let name = Self::validate_name(name)?;
        let category_id = category_id
            .ok_or_else(|| ProductError::Validation("Category ID is required".into()))?;
        let base_unit = base_unit
            .map(|value| value.trim().to_uppercase())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "UNIT".to_owned());
        Self::validate_lot(&base_unit, sell_by_lot, lot_type, units_per_lot)?;
        let normalized_lot_type = if sell_by_lot {
            LotType::from_or_null(lot_type).map(|value| value.code().to_owned())
        } else {
            None
        };
        Ok(Self {
            id: Uuid::new_v4(),
            code,
            name,
            description: description.map(str::to_owned),
            category_id,
            composite,
            base_unit,
            sell_by_lot,
            lot_type: normalized_lot_type,
            units_per_lot: if sell_by_lot { units_per_lot } else { None },
            active: true,
            photo: None,
            purchase_price,
            components: Vec::new(),
            product_prices: Vec::new(),
            created_at: String::new(),
            updated_at: String::new(),
        })
    }

    pub fn reconstitute(
        id: Uuid,
        code: String,
        name: String,
        description: Option<String>,
        category_id: Uuid,
        composite: bool,
        base_unit: String,
        sell_by_lot: bool,
        lot_type: Option<String>,
        units_per_lot: Option<i32>,
        active: bool,
        photo: Option<String>,
        purchase_price: Option<Decimal>,
        components: Vec<ProductComponent>,
        product_prices: Vec<ProductPrice>,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            code,
            name,
            description,
            category_id,
            composite,
            base_unit: if base_unit.trim().is_empty() {
                "UNIT".to_owned()
            } else {
                base_unit
            },
            sell_by_lot,
            lot_type,
            units_per_lot,
            active,
            photo,
            purchase_price,
            components,
            product_prices,
            created_at,
            updated_at,
        }
    }

    pub fn update(
        &mut self,
        name: Option<&str>,
        description: Option<&str>,
        category_id: Option<Uuid>,
        purchase_price: Option<Decimal>,
        active: Option<bool>,
    ) -> Result<(), ProductError> {
        self.name = Self::validate_name(name)?;
        let category_id = category_id
            .ok_or_else(|| ProductError::Validation("Category ID is required".into()))?;
        self.description = description.map(str::to_owned);
        self.category_id = category_id;
        self.purchase_price = purchase_price;
        if let Some(active) = active {
            self.active = active;
        }
        Ok(())
    }

    pub fn update_lot(
        &mut self,
        sell_by_lot: Option<bool>,
        lot_type: Option<&str>,
        units_per_lot: Option<i32>,
    ) -> Result<(), ProductError> {
        let effective = sell_by_lot.unwrap_or(false);
        Self::validate_lot(&self.base_unit, effective, lot_type, units_per_lot)?;
        self.sell_by_lot = effective;
        self.lot_type = if effective {
            LotType::from_or_null(lot_type).map(|value| value.code().to_owned())
        } else {
            None
        };
        self.units_per_lot = if effective { units_per_lot } else { None };
        Ok(())
    }

    fn validate_lot(
        base_unit: &str,
        sell_by_lot: bool,
        lot_type: Option<&str>,
        units_per_lot: Option<i32>,
    ) -> Result<(), ProductError> {
        if !sell_by_lot {
            return Ok(());
        }
        if !base_unit.eq_ignore_ascii_case("UNIT") {
            return Err(ProductError::Validation(
                "Lots can only be sold for products measured in units".into(),
            ));
        }
        if LotType::from_or_null(lot_type).is_none() {
            return Err(ProductError::Validation("Lot type is required".into()));
        }
        if units_per_lot.unwrap_or(0) <= 0 {
            return Err(ProductError::Validation(
                "Units per lot must be greater than zero".into(),
            ));
        }
        Ok(())
    }

    pub fn make_composite(&mut self) {
        self.composite = true;
    }

    pub fn set_product_prices(&mut self, prices: Vec<ProductPrice>) {
        self.product_prices = prices;
    }

    pub fn set_components(&mut self, components: Vec<ProductComponent>) -> Result<(), ProductError> {
        if !self.composite {
            return Err(ProductError::Conflict(
                "Cannot set components on a non-composite product".into(),
            ));
        }
        self.components = components;
        Ok(())
    }

    pub fn assign_photo(&mut self, photo: String) {
        self.photo = Some(photo);
    }

    pub fn remove_photo(&mut self) {
        self.photo = None;
    }

    pub fn set_timestamps(&mut self, created_at: String, updated_at: String) {
        self.created_at = created_at;
        self.updated_at = updated_at;
    }

    fn validate_code(code: Option<&str>) -> Result<String, ProductError> {
        let value = code.map(str::trim).unwrap_or_default();
        if value.is_empty() {
            return Err(ProductError::Validation(
                "Product code cannot be null or blank".into(),
            ));
        }
        if value.chars().count() > 50 {
            return Err(ProductError::Validation(
                "Product code cannot exceed 50 characters".into(),
            ));
        }
        Ok(value.to_uppercase())
    }

    fn validate_name(name: Option<&str>) -> Result<String, ProductError> {
        let value = name.map(str::trim).unwrap_or_default();
        if value.is_empty() {
            return Err(ProductError::Validation(
                "Product name cannot be null or blank".into(),
            ));
        }
        if value.chars().count() > 200 {
            return Err(ProductError::Validation(
                "Product name cannot exceed 200 characters".into(),
            ));
        }
        Ok(value.to_owned())
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn code(&self) -> &str {
        &self.code
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
    pub fn category_id(&self) -> Uuid {
        self.category_id
    }
    pub fn composite(&self) -> bool {
        self.composite
    }
    pub fn base_unit(&self) -> &str {
        &self.base_unit
    }
    pub fn sell_by_lot(&self) -> bool {
        self.sell_by_lot
    }
    pub fn lot_type(&self) -> Option<&str> {
        self.lot_type.as_deref()
    }
    pub fn units_per_lot(&self) -> Option<i32> {
        self.units_per_lot
    }
    pub fn active(&self) -> bool {
        self.active
    }
    pub fn photo(&self) -> Option<&str> {
        self.photo.as_deref()
    }
    pub fn purchase_price(&self) -> Option<&Decimal> {
        self.purchase_price.as_ref()
    }
    pub fn components(&self) -> &[ProductComponent] {
        &self.components
    }
    pub fn product_prices(&self) -> &[ProductPrice] {
        &self.product_prices
    }
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
    pub fn updated_at(&self) -> &str {
        &self.updated_at
    }
}
