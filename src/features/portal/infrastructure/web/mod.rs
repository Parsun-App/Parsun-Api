pub mod portal_auth_controller;
pub mod portal_dashboard_controller;
pub mod portal_invoice_controller;
pub mod portal_notification_controller;
pub mod portal_order_controller;
pub mod portal_payment_controller;
pub mod portal_product_controller;
pub mod portal_profile_controller;
pub mod portal_quote_controller;
pub mod routes;

use uuid::Uuid;

use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::config::portal_bean_config::portal_repository;
use crate::features::portal::infrastructure::persistence::adapters::PostgresPortalRepository;
use crate::shared::infrastructure::security::JwtUser;

pub fn repository() -> PostgresPortalRepository {
    portal_repository()
}

pub fn to_http(error: PortalError) -> laravel::Error {
    let status = match &error {
        PortalError::Unauthorized(_) => 401,
        PortalError::Forbidden(_) => 403,
        PortalError::NotFound(_) => 404,
        PortalError::Conflict(_) => 409,
        PortalError::Validation(_) => 400,
        PortalError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        to_http(PortalError::Validation(format!("Invalid id: {raw}")))
    })
}

pub fn customer_id(user: &JwtUser) -> laravel::Result<Uuid> {
    if user.role != "PORTAL_CUSTOMER" {
        return Err(to_http(PortalError::Forbidden(
            "Portal customer role is required".into(),
        )));
    }
    Ok(user.id)
}

pub mod permissions;
