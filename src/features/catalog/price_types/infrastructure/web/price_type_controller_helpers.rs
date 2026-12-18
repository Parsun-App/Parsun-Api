use crate::features::catalog::price_types::application::create::request::CreatePriceTypeRequest;
use crate::features::catalog::price_types::application::create::use_case::CreatePriceTypeUseCase;
use crate::features::catalog::price_types::application::delete::use_case::DeletePriceTypeUseCase;
use crate::features::catalog::price_types::application::dto::response::PriceTypeResponse;
use crate::features::catalog::price_types::application::exceptions::PriceTypeError;
use crate::features::catalog::price_types::application::queries::use_case::{
    GetPriceTypeUseCase, ListPriceTypesQuery, ListPriceTypesUseCase,
};
use crate::features::catalog::price_types::application::update::request::UpdatePriceTypeRequest;
use crate::features::catalog::price_types::application::update::use_case::UpdatePriceTypeUseCase;
use crate::features::catalog::price_types::infrastructure::persistence::adapters::PostgresPriceTypeRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: PriceTypeError) -> laravel::Error {
    let status = match &error {
        PriceTypeError::NotFound(_) => 404,
        PriceTypeError::DuplicateName(_) => 409,
        PriceTypeError::InUse(_) => 409,
        PriceTypeError::Validation(_) => 400,
        PriceTypeError::Forbidden(_) => 403,
        PriceTypeError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            PriceTypeError::Validation(format!("Invalid price type id: {raw}")),
        )
    })
}

pub(crate) fn repository() -> PostgresPriceTypeRepository {
    PostgresPriceTypeRepository::new()
}
