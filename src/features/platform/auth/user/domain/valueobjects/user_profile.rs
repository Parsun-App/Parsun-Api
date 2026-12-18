use laravel::db;
use serde::{Deserialize, Serialize};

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

#[laravel::input]
#[validate(anyone)]
#[derive(Debug, Clone, Serialize, PartialEq, Eq, db::Json)]
#[serde(rename_all = "camelCase")]
pub struct Address {
    pub street: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub country: Option<String>,
    pub postal_code: Option<String>,
}

impl Address {
    pub fn validated(
        street: Option<&str>,
        city: Option<&str>,
        region: Option<&str>,
        country: Option<&str>,
        postal_code: Option<&str>,
    ) -> Result<Self, String> {
        Ok(Self {
            street: validate_text(street, 200, false)?,
            city: validate_text(city, 100, false)?,
            region: validate_text(region, 100, false)?,
            country: validate_text(country, 100, false)?,
            postal_code: validate_text(postal_code, 20, false)?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserProfile {
    pub first_name: String,
    pub last_name: String,
    pub address: Option<Address>,
    pub phone: Option<String>,
}

impl UserProfile {
    pub fn validated(
        first_name: Option<&str>,
        last_name: Option<&str>,
        address: Option<Address>,
        phone: Option<&str>,
    ) -> Result<Self, String> {
        let first_name = validate_text(first_name, 100, true)?.unwrap_or_default();
        let last_name = validate_text(last_name, 100, true)?.unwrap_or_default();
        let phone = match phone {
            Some(value) => {
                let cleaned: String = value
                    .chars()
                    .filter(|c| !matches!(c, ' ' | '(' | ')' | '.' | '-'))
                    .collect();
                if cleaned.is_empty() {
                    None
                } else {
                    let digits = cleaned.strip_prefix('+').unwrap_or(&cleaned);
                    if digits.len() < 7
                        || digits.len() > 15
                        || !digits.chars().all(|c| c.is_ascii_digit())
                        || (cleaned.matches('+').count() > 1)
                        || (cleaned.contains('+') && !cleaned.starts_with('+'))
                    {
                        return Err("Invalid phone number".into());
                    }
                    Some(cleaned)
                }
            }
            None => None,
        };
        Ok(Self {
            first_name,
            last_name,
            address,
            phone,
        })
    }
}
