use super::super::entity::supplier::SupplierError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailAddress(String);

impl EmailAddress {
    pub fn new(value: &str) -> Result<Self, SupplierError> {
        if value.trim().is_empty() {
            return Err(SupplierError::Validation(
                "Email address cannot be null or blank".into(),
            ));
        }
        let normalized = value.trim().to_lowercase();
        if !valid_email(&normalized) {
            return Err(SupplierError::Validation(format!(
                "Invalid email address format: {value}"
            )));
        }
        Ok(Self(normalized))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

fn valid_email(value: &str) -> bool {
    let mut parts = value.split('@');
    let Some(local) = parts.next() else {
        return false;
    };
    let Some(domain) = parts.next() else {
        return false;
    };
    if parts.next().is_some() || local.is_empty() || domain.is_empty() {
        return false;
    }
    let local_ok = local
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '%' | '+' | '-'));
    let domain_ok = domain
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-'));
    let Some((_, tld)) = domain.rsplit_once('.') else {
        return false;
    };
    local_ok && domain_ok && tld.len() >= 2 && tld.chars().all(|ch| ch.is_ascii_alphabetic())
}
