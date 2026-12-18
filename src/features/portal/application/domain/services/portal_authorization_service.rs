use uuid::Uuid;

use crate::features::portal::application::domain::repository::ProductRepository;
use crate::features::portal::application::exceptions::portal_exception::PortalError;

pub struct PortalAuthorizationService;

impl PortalAuthorizationService {
    pub fn require_ownership(customer_id: Uuid, owner_customer_id: Uuid, resource: &str) -> Result<(), PortalError> {
        if customer_id != owner_customer_id {
            return Err(PortalError::Forbidden(format!(
                "{resource} does not belong to current customer"
            )));
        }
        Ok(())
    }

    pub async fn require_product_access<R: ProductRepository>(
        repository: &R,
        customer_id: Uuid,
        product_id: Uuid,
    ) -> Result<(), PortalError> {
        if !repository.product_accessible(customer_id, product_id).await? {
            return Err(PortalError::Forbidden(
                "Product is not available in an assigned warehouse".into(),
            ));
        }
        Ok(())
    }

    pub fn validate_raw_password(raw: &str) -> Result<(), PortalError> {
        if raw.is_empty() {
            return Err(PortalError::Validation("Password cannot be null or empty".into()));
        }
        if raw.chars().count() < 8 {
            return Err(PortalError::Validation(
                "Password must be at least 8 characters long".into(),
            ));
        }
        if raw.chars().count() > 100 {
            return Err(PortalError::Validation("Password cannot exceed 100 characters".into()));
        }
        if !raw.chars().any(|c| c.is_uppercase()) {
            return Err(PortalError::Validation(
                "Password must contain at least one uppercase letter".into(),
            ));
        }
        if !raw.chars().any(|c| c.is_lowercase()) {
            return Err(PortalError::Validation(
                "Password must contain at least one lowercase letter".into(),
            ));
        }
        if !raw.chars().any(|c| c.is_ascii_digit()) {
            return Err(PortalError::Validation(
                "Password must contain at least one digit".into(),
            ));
        }
        if !raw.chars().any(|c| "!@#$%^&*()_+-=[]{};':\"\\|,.<>/?".contains(c)) {
            return Err(PortalError::Validation(
                "Password must contain at least one special character".into(),
            ));
        }
        Ok(())
    }
}
