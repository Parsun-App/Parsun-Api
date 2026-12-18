use uuid::Uuid;

use crate::features::catalog::categories::application::exceptions::CategoryError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    id: Uuid,
    name: String,
    description: Option<String>,
    active: bool,
    created_at: String,
    updated_at: String,
}

impl Category {
    pub fn create(name: &str, description: Option<&str>) -> Result<Self, CategoryError> {
        let name = Self::validate_name(name)?;
        let description = Self::validate_description(description)?;
        Ok(Self {
            id: Uuid::new_v4(),
            name,
            description,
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

    pub fn update(&mut self, name: &str, description: Option<&str>, active: Option<bool>) -> Result<(), CategoryError> {
        self.name = Self::validate_name(name)?;
        self.description = Self::validate_description(description)?;
        if let Some(active) = active {
            self.active = active;
        }
        Ok(())
    }

    pub fn deactivate(&mut self) {
        self.active = false;
    }

    fn validate_name(name: &str) -> Result<String, CategoryError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(CategoryError::Validation(
                "Category name cannot be null or blank".into(),
            ));
        }
        let length = trimmed.chars().count();
        if length < 2 {
            return Err(CategoryError::Validation(
                "Category name must be at least 2 characters".into(),
            ));
        }
        if length > 100 {
            return Err(CategoryError::Validation(
                "Category name cannot exceed 100 characters".into(),
            ));
        }
        Ok(trimmed.to_owned())
    }

    fn validate_description(description: Option<&str>) -> Result<Option<String>, CategoryError> {
        if let Some(description) = description {
            if description.chars().count() > 300 {
                return Err(CategoryError::Validation(
                    "Category description cannot exceed 300 characters".into(),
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
