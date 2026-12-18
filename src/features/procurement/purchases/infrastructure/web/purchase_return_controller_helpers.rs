use crate::features::procurement::purchases::application::returns::create::request::create_purchase_return_request::CreatePurchaseReturnRequest;
use crate::features::procurement::purchases::application::returns::create::use_case::create_purchase_return_use_case::CreatePurchaseReturnUseCase;
use crate::features::procurement::purchases::application::returns::delete::use_case::delete_purchase_return_use_case::DeletePurchaseReturnUseCase;
use crate::features::procurement::purchases::application::returns::dto::request::list_purchase_returns_query::ListPurchaseReturnsQuery;
use crate::features::procurement::purchases::application::returns::dto::response::purchase_return_list_response::PurchaseReturnListResponse;
use crate::features::procurement::purchases::application::returns::dto::response::purchase_return_response::PurchaseReturnResponse;
use crate::features::procurement::purchases::application::returns::get::use_case::get_purchase_return_by_id_use_case::GetPurchaseReturnByIdUseCase;
use crate::features::procurement::purchases::application::returns::list::use_case::list_purchase_returns_use_case::ListPurchaseReturnsUseCase;
use crate::features::procurement::purchases::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;
use crate::features::procurement::purchases::infrastructure::config::purchase_config;
use crate::features::procurement::purchases::infrastructure::config::purchase_return_config;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: PurchaseReturnError) -> laravel::Error {
    let status = match &error {
        PurchaseReturnError::NotFound(_) | PurchaseReturnError::PurchaseNotFound(_) => 404,
        PurchaseReturnError::Validation(_) => 400,
        PurchaseReturnError::InvalidState(_) => 409,
        PurchaseReturnError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            PurchaseReturnError::Validation(format!("Invalid purchase return id: {raw}")),
        )
    })
}

pub(crate) fn parse_purchase_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            PurchaseReturnError::Validation(format!("Invalid purchase id: {raw}")),
        )
    })
}
