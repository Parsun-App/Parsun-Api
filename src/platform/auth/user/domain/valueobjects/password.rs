pub fn validate_raw_password(raw: Option<&str>) -> Result<(), String> {
    let Some(raw) = raw else {
        return Err("Password cannot be null or empty".into());
    };
    if raw.is_empty() {
        return Err("Password cannot be null or empty".into());
    }
    if raw.chars().count() < 8 {
        return Err("Password must be at least 8 characters long".into());
    }
    if raw.chars().count() > 100 {
        return Err("Password cannot exceed 100 characters".into());
    }
    if !raw.chars().any(|c| c.is_ascii_uppercase()) {
        return Err("Password must contain at least one uppercase letter".into());
    }
    if !raw.chars().any(|c| c.is_ascii_lowercase()) {
        return Err("Password must contain at least one lowercase letter".into());
    }
    if !raw.chars().any(|c| c.is_ascii_digit()) {
        return Err("Password must contain at least one digit".into());
    }
    let special = "!@#$%^&*()_+-=[]{};':\"\\|,.<>/?";
    if !raw.chars().any(|c| special.contains(c)) {
        return Err("Password must contain at least one special character".into());
    }
    Ok(())
}
