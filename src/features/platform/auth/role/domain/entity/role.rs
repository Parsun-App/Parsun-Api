use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    id: Uuid,
    name: String,
    description: Option<String>,
    active: bool,
    version: i64,
    system_key: Option<String>,
    codes: Vec<String>,
}

impl Role {
    pub fn new(
        id: Uuid,
        name: &str,
        description: Option<&str>,
        active: bool,
        version: i64,
        system_key: Option<String>,
        codes: Vec<String>,
    ) -> Result<Self, String> {
        let name = validate_text(Some(name), 100, true)?.unwrap_or_default();
        let description = validate_text(description, 500, false)?;
        Ok(Self {
            id,
            name,
            description,
            active,
            version,
            system_key,
            codes,
        })
    }

    pub fn reconstitute(
        id: Uuid,
        name: String,
        description: Option<String>,
        active: bool,
        version: i64,
        system_key: Option<String>,
        codes: Vec<String>,
    ) -> Self {
        Self {
            id,
            name,
            description,
            active,
            version,
            system_key,
            codes,
        }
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
    pub fn version(&self) -> i64 {
        self.version
    }
    pub fn system_key(&self) -> Option<&str> {
        self.system_key.as_deref()
    }
    pub fn codes(&self) -> &[String] {
        &self.codes
    }
    pub fn system_administrator(&self) -> bool {
        self.system_key.as_deref() == Some("SYSTEM_ADMIN")
    }
}

pub fn validate_text(value: Option<&str>, max: usize, required: bool) -> Result<Option<String>, String> {
    let Some(value) = value else {
        if required {
            return Err("Required text is missing".into());
        }
        return Ok(None);
    };
    let trimmed = value.trim();
    if (required && trimmed.is_empty()) || trimmed.chars().count() > max {
        return Err(format!("Invalid text length (maximum {max})"));
    }
    Ok(Some(trimmed.to_owned()))
}
