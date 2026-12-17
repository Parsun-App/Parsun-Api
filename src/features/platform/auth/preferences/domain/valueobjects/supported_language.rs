pub fn require(code: Option<&str>) -> Result<String, String> {
    match code {
        Some("es") => Ok("es".to_owned()),
        Some("en") => Ok("en".to_owned()),
        Some(_) => Err("Unsupported language".into()),
        None => Ok("es".to_owned()),
    }
}

pub fn require_value(code: &str) -> Result<String, String> {
    require(Some(code))
}
