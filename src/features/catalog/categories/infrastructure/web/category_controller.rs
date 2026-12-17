use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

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

fn to_http(error: CategoryError) -> laravel::Error {
    let status = match &error {
        CategoryError::NotFound(_) => 404,
        CategoryError::DuplicateName(_) => 409,
        CategoryError::HasActiveProducts(_) => 409,
        CategoryError::Validation(_) => 400,
        CategoryError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, CategoryError::Validation(format!("Invalid category id: {raw}")))
    })
}

fn repository() -> PostgresCategoryRepository { PostgresCategoryRepository::new() }

pub async fn create(
    Authenticated(_user): Authenticated<JwtUser>,
    Json(request): Json<CreateCategoryRequest>,
) -> laravel::Result<Created<CategoryDetailResponse>> {
    let use_case = CreateCategoryUseCase::new(repository());
    Ok(Created(use_case.execute(request).await.map_err(to_http)?))
}

pub async fn get_all(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListCategoriesQuery>,
) -> laravel::Result<Json<PageResponse<CategoryListResponse>>> {
    let use_case = ListCategoriesUseCase::new(repository());
    Ok(Json(use_case.execute(query).await.map_err(to_http)?))
}

pub async fn get_by_id(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<CategoryDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = GetCategoryUseCase::new(repository());
    Ok(Json(use_case.execute(id).await.map_err(to_http)?))
}

pub async fn update(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdateCategoryRequest>,
) -> laravel::Result<Json<CategoryDetailResponse>> {
    let id = parse_id(id)?;
    let current_active: Option<bool> = laravel::db::query!("SELECT active FROM categories WHERE id = {id}")
        .scalar::<bool>()
        .await?;
    if let Some(current_active) = current_active {
        crate::features::platform::auth::authorization::application::services::access_service::require_active_toggle_if_changed(
            user.id,
            current_active,
            request.active,
        )
        .await
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(error.status(), error))?;
    }
    let use_case = UpdateCategoryUseCase::new(repository());
    Ok(Json(use_case.execute(id, request).await.map_err(to_http)?))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeleteCategoryUseCase::new(repository());
    use_case.execute(id).await.map_err(to_http)?;
    Ok(NoContent)
}
