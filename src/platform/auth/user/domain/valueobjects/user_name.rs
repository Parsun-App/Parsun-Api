pub fn parse(value: Option<&str>) -> Result<String, String> {
    let Some(value) = value else {
        return Err("User name cannot be null or empty".into());
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err("User name cannot be null or empty".into());
    }
    let len = trimmed.chars().count();
    if len < 2 {
        return Err("User name must be at least 2 characters long".into());
    }
    if len > 100 {
        return Err("User name cannot exceed 100 characters".into());
    }
    Ok(trimmed.to_owned())
}
