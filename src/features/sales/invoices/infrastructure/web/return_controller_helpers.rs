pub use crate::features::sales::invoices::application::dto::query::return_query::ListReturnsQuery;
use crate::features::sales::invoices::application::returns::create::request::create_return_request::CreateReturnRequest;
use crate::features::sales::invoices::application::returns::create::use_case::create_return_use_case::CreateReturnUseCase;
use crate::features::sales::invoices::application::returns::delete::use_case::delete_return_use_case::DeleteReturnUseCase;
use crate::features::sales::invoices::application::returns::dto::response::return_list_response::ReturnListResponse;
use crate::features::sales::invoices::application::returns::dto::response::return_response::ReturnResponse;
use crate::features::sales::invoices::application::returns::get::use_case::get_return_by_id_use_case::GetReturnByIdUseCase;
use crate::features::sales::invoices::application::returns::list::use_case::get_all_returns_use_case::GetAllReturnsUseCase;
use crate::features::sales::invoices::domain::exceptions::ReturnError;
use crate::features::sales::invoices::infrastructure::persistence::adapters::postgres_return_repository::PostgresReturnRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: ReturnError) -> laravel::Error {
    let status = match &error {
        ReturnError::NotFound(_) => 404,
        ReturnError::InvalidState(_) => 409,
        ReturnError::Validation(_) => 400,
        ReturnError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            ReturnError::Validation(format!("Invalid return id: {raw}")),
        )
    })
}

pub(crate) fn parse_invoice_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            ReturnError::Validation(format!("Invalid invoice id: {raw}")),
        )
    })
}

pub(crate) fn repository() -> PostgresReturnRepository {
    PostgresReturnRepository::new()
}
