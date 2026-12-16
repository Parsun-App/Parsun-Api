use super::super::entity::supplier::SupplierError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rif(String);

impl Rif {
    pub fn new(value: &str) -> Result<Self, SupplierError> {
        if value.trim().is_empty() {
            return Err(SupplierError::Validation(
                "RIF cannot be null or blank".into(),
            ));
        }
        let trimmed = value.trim().to_uppercase();
        if !valid_rif(&trimmed) {
            return Err(SupplierError::Validation(
                "Invalid RIF format. Expected format: X-XXXXXXXX-X (e.g., J-12345678-9)".into(),
            ));
        }
        Ok(Self(trimmed))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

fn valid_rif(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 12 {
        return false;
    }
    if !matches!(bytes[0], b'V' | b'J' | b'G' | b'E' | b'C' | b'P') {
        return false;
    }
    if bytes[1] != b'-' || bytes[10] != b'-' {
        return false;
    }
    if !bytes[2..10].iter().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    bytes[11].is_ascii_digit()
}
