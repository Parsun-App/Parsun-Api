pub fn parse(value: Option<&str>) -> Result<String, String> {
    let Some(value) = value else {
        return Err("Email cannot be null or empty".into());
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err("Email cannot be null or empty".into());
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return Err(format!("Invalid email format: {trimmed}"));
    };
    if local.is_empty() || domain.is_empty() || domain.contains('@') {
        return Err(format!("Invalid email format: {trimmed}"));
    }
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '&' | '*' | '-' | '.');
    if !local.chars().all(allowed) || local.contains("..") || local.starts_with('.') || local.ends_with('.') {
        return Err(format!("Invalid email format: {trimmed}"));
    }
    let parts: Vec<&str> = domain.split('.').collect();
    if parts.len() < 2 || parts.iter().any(|part| part.is_empty()) {
        return Err(format!("Invalid email format: {trimmed}"));
    }
    let tld = parts.last().copied().unwrap_or("");
    if tld.len() < 2 || tld.len() > 7 || !tld.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(format!("Invalid email format: {trimmed}"));
    }
    if !domain
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
    {
        return Err(format!("Invalid email format: {trimmed}"));
    }
    if trimmed.len() > 255 {
        return Err("Email cannot exceed 255 characters".into());
    }
    Ok(trimmed.to_ascii_lowercase())
}
