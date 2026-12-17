use uuid::Uuid;

use crate::features::inventory::warehouses::management::application::exceptions::WarehouseError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warehouse {
    id: Uuid,
    code: String,
    name: String,
    address: Option<String>,
    state: Option<String>,
    municipality: Option<String>,
    postal_code: Option<String>,
    active: bool,
    created_at: String,
    updated_at: String,
}

impl Warehouse {
    pub fn create(
        code: &str,
        name: &str,
        address: Option<String>,
        state: Option<String>,
        municipality: Option<String>,
        postal_code: Option<String>,
    ) -> Result<Self, WarehouseError> {
        let code = Self::validate_code(code)?;
        let name = Self::validate_name(name)?;
        Ok(Self {
            id: Uuid::new_v4(),
            code,
            name,
            address,
            state,
            municipality,
            postal_code,
            active: true,
            created_at: String::new(),
            updated_at: String::new(),
        })
    }

    pub fn reconstitute(
        id: Uuid,
        code: String,
        name: String,
        address: Option<String>,
        state: Option<String>,
        municipality: Option<String>,
        postal_code: Option<String>,
        active: bool,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            code: code.trim().to_uppercase(),
            name: name.trim().to_owned(),
            address,
            state,
            municipality,
            postal_code,
            active,
            created_at,
            updated_at,
        }
    }

    pub fn update(
        &mut self,
        name: &str,
        address: Option<String>,
        state: Option<String>,
        municipality: Option<String>,
        postal_code: Option<String>,
        active: Option<bool>,
    ) -> Result<(), WarehouseError> {
        self.name = Self::validate_name(name)?;
        self.address = address;
        self.state = state;
        self.municipality = municipality;
        self.postal_code = postal_code;
        if let Some(active) = active {
            self.active = active;
        }
        self.updated_at = String::new();
        Ok(())
    }

    pub fn deactivate(&mut self) {
        self.active = false;
        self.updated_at = String::new();
    }

    fn validate_code(code: &str) -> Result<String, WarehouseError> {
        let trimmed = code.trim();
        if trimmed.is_empty() {
            return Err(WarehouseError::Validation(
                "Warehouse code cannot be blank".into(),
            ));
        }
        if trimmed.chars().count() > 50 {
            return Err(WarehouseError::Validation(
                "Warehouse code cannot exceed 50 characters".into(),
            ));
        }
        Ok(trimmed.to_uppercase())
    }

    fn validate_name(name: &str) -> Result<String, WarehouseError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(WarehouseError::Validation(
                "Warehouse name cannot be blank".into(),
            ));
        }
        if trimmed.chars().count() > 100 {
            return Err(WarehouseError::Validation(
                "Warehouse name cannot exceed 100 characters".into(),
            ));
        }
        Ok(trimmed.to_owned())
    }

    pub fn id(&self) -> Uuid { self.id }
    pub fn code(&self) -> &str { &self.code }
    pub fn name(&self) -> &str { &self.name }
    pub fn address(&self) -> Option<&str> { self.address.as_deref() }
    pub fn state(&self) -> Option<&str> { self.state.as_deref() }
    pub fn municipality(&self) -> Option<&str> { self.municipality.as_deref() }
    pub fn postal_code(&self) -> Option<&str> { self.postal_code.as_deref() }
    pub fn is_active(&self) -> bool { self.active }
    pub fn created_at(&self) -> &str { &self.created_at }
    pub fn updated_at(&self) -> &str { &self.updated_at }
}
