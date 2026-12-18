use uuid::Uuid;

use crate::features::catalog::price_types::application::exceptions::PriceTypeError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceType {
    id: Uuid,
    name: String,
    description: Option<String>,
    active: bool,
    created_at: String,
    updated_at: String,
}

impl PriceType {
    pub fn create(name: &str, description: Option<&str>) -> Result<Self, PriceTypeError> {
        Ok(Self {
            id: Uuid::new_v4(),
            name: Self::validate_name(name)?,
            description: Self::validate_description(description)?,
            active: true,
            created_at: String::new(),
            updated_at: String::new(),
        })
    }

    pub fn reconstitute(
        id: Uuid,
        name: String,
        description: Option<String>,
        active: bool,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            name,
            description,
            active,
            created_at,
            updated_at,
        }
    }

    pub fn update(
        &mut self,
        name: &str,
        description: Option<&str>,
        active: Option<bool>,
    ) -> Result<(), PriceTypeError> {
        self.name = Self::validate_name(name)?;
        self.description = Self::validate_description(description)?;
        if let Some(active) = active {
            self.active = active;
        }
        Ok(())
    }

    fn validate_name(name: &str) -> Result<String, PriceTypeError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(PriceTypeError::Validation(
                "Price type name cannot be null or blank".into(),
            ));
        }
        if trimmed.chars().count() > 100 {
            return Err(PriceTypeError::Validation(
                "Price type name cannot exceed 100 characters".into(),
            ));
        }
        Ok(trimmed.to_owned())
    }

    fn validate_description(description: Option<&str>) -> Result<Option<String>, PriceTypeError> {
        if let Some(description) = description {
            if description.chars().count() > 500 {
                return Err(PriceTypeError::Validation(
                    "Price type description cannot exceed 500 characters".into(),
                ));
            }
        }
        Ok(description.map(str::to_owned))
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
    pub fn active(&self) -> bool {
        self.active
    }
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
    pub fn updated_at(&self) -> &str {
        &self.updated_at
    }
}
