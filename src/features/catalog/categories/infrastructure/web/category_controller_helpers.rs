use crate::features::catalog::categories::application::create::request::CreateCategoryRequest;
use crate::features::catalog::categories::application::create::use_case::CreateCategoryUseCase;
use crate::features::catalog::categories::application::delete::use_case::DeleteCategoryUseCase;
use crate::features::catalog::categories::application::dto::response::{CategoryDetailResponse, CategoryListResponse};
use crate::features::catalog::categories::application::exceptions::CategoryError;
use crate::features::catalog::categories::application::queries::use_case::{
    GetCategoryUseCase, ListCategoriesQuery, ListCategoriesUseCase,
};
use crate::features::catalog::categories::application::update::request::UpdateCategoryRequest;
use crate::features::catalog::categories::application::update::use_case::UpdateCategoryUseCase;
use crate::features::catalog::categories::infrastructure::persistence::adapters::PostgresCategoryRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: CategoryError) -> laravel::Error {
    let status = match &error {
        CategoryError::NotFound(_) => 404,
        CategoryError::DuplicateName(_) => 409,
        CategoryError::HasActiveProducts(_) => 409,
        CategoryError::Validation(_) => 400,
        CategoryError::Forbidden(_) => 403,
        CategoryError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            CategoryError::Validation(format!("Invalid category id: {raw}")),
        )
    })
}

pub(crate) fn repository() -> PostgresCategoryRepository {
    PostgresCategoryRepository::new()
}
