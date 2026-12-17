use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent, UploadedFile};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::catalog::products::application::create::request::CreateProductRequest;
use crate::features::catalog::products::application::create::use_case::CreateProductUseCase;
use crate::features::catalog::products::application::delete::use_case::DeleteProductUseCase;
use crate::features::catalog::products::application::dto::request::{ListLowStockQuery, ListProductsQuery};
use crate::features::catalog::products::application::dto::response::{ProductDetailResponse, ProductListResponse};
use crate::features::catalog::products::application::photos::use_case::{RemoveProductPhotoUseCase, UploadProductPhotoUseCase};
use crate::features::catalog::products::application::queries::use_case::{GetProductUseCase, ListProductsUseCase};
use crate::features::catalog::products::application::stock::response::product_stock_by_warehouse_response::ProductStockByWarehouseResponse;
use crate::features::catalog::products::application::stock::use_case::GetProductStockUseCase;
use crate::features::catalog::products::application::transactions::response::product_with_stock_response::ProductWithStockResponse;
use crate::features::catalog::products::application::transactions::use_case::GetProductsForTransactionUseCase;
use crate::features::catalog::products::application::update::request::UpdateProductRequest;
use crate::features::catalog::products::application::update::use_case::UpdateProductUseCase;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::infrastructure::integration::local_product_file_storage_gateway_adapter::LocalProductFileStorageGatewayAdapter;
use crate::features::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::input]
#[validate(anyone)]
pub struct UploadProductPhotoRequest {
    pub file: UploadedFile,
}

fn to_http(error: ProductError) -> laravel::Error {
    let status = match &error {
        ProductError::NotFound(_) => 404,
        ProductError::CategoryNotFound(_) => 404,
        ProductError::PriceTypeNotFound(_) => 404,
        ProductError::CustomerNotFound(_) => 404,
        ProductError::Validation(_) => 400,
        ProductError::DuplicateCode(_) => 409,
        ProductError::DuplicateComponent(_) => 409,
        ProductError::CompositeCannotBeComponent(_) => 409,
        ProductError::HasAssociatedRecords(_) => 409,
        ProductError::HasStock(_) => 409,
        ProductError::Conflict(_) => 409,
        ProductError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            ProductError::Validation(format!("Invalid product id: {raw}")),
        )
    })
}

fn repository() -> PostgresProductRepository {
    PostgresProductRepository::new()
}

fn storage() -> LocalProductFileStorageGatewayAdapter {
    LocalProductFileStorageGatewayAdapter::new()
}

pub async fn create(
    Authenticated(_user): Authenticated<JwtUser>,
    Json(request): Json<CreateProductRequest>,
) -> laravel::Result<Created<ProductDetailResponse>> {
    let use_case = CreateProductUseCase::new(repository());
    let response = use_case.execute(request).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list_products(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListProductsQuery>,
) -> laravel::Result<Response> {
    if query.customer_id.is_some() {
        let customer_id = query.customer_id.unwrap();
        let customer_ids = match query.customer_ids {
            Some(raw) if !raw.trim().is_empty() => raw
                .split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(|part| Uuid::parse_str(part))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| laravel::abort(400))?,
            _ => vec![customer_id],
        };
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(20);
        let use_case = GetProductsForTransactionUseCase::new(repository());
        let response = use_case
            .execute(
                customer_ids,
                query.search,
                query.category_id,
                query.composite,
                query.with_stock,
                page,
                size,
            )
            .await
            .map_err(to_http)?;
        return Ok(Json::<PageResponse<ProductWithStockResponse>>(response).into_response());
    }
    let use_case = ListProductsUseCase::new(repository());
    let response = use_case.execute(query).await.map_err(to_http)?;
    Ok(Json::<PageResponse<ProductListResponse>>(response).into_response())
}

pub async fn low_stock(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListLowStockQuery>,
) -> laravel::Result<Json<PageResponse<ProductListResponse>>> {
    let use_case = ListProductsUseCase::new(repository());
    let response = use_case.execute_low_stock(query).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<ProductDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = GetProductUseCase::new(repository());
    let response = use_case.execute(id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn update(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdateProductRequest>,
) -> laravel::Result<Json<ProductDetailResponse>> {
    let id = parse_id(id)?;
    let current_active: Option<bool> = laravel::db::query!("SELECT active FROM products WHERE id = {id}")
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
    let use_case = UpdateProductUseCase::new(repository());
    let response = use_case.execute(id, request).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeleteProductUseCase::new(repository());
    use_case.execute(id).await.map_err(to_http)?;
    Ok(NoContent)
}

pub async fn get_stock(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<Vec<ProductStockByWarehouseResponse>>> {
    let id = parse_id(id)?;
    let use_case = GetProductStockUseCase::new(repository());
    let response = use_case.execute(id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn upload_photo(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Valid(form): Valid<UploadProductPhotoRequest>,
) -> laravel::Result<Json<ProductDetailResponse>> {
    let id = parse_id(id)?;
    let original_filename = form.file.client_name().to_owned();
    let content_type = form
        .file
        .content_type()
        .or_else(|| form.file.client_content_type())
        .map(str::to_owned);
    let bytes = form.file.bytes().await.map_err(|error| {
        crate::shared::infrastructure::i18n::http_error(
            500,
            ProductError::Infrastructure(format!("Failed to read upload: {error}")),
        )
    })?;
    let use_case = UploadProductPhotoUseCase::new(repository(), storage());
    let response = use_case
        .execute(id, &original_filename, bytes, content_type.as_deref())
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn remove_photo(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = RemoveProductPhotoUseCase::new(repository(), storage());
    use_case.execute(id).await.map_err(to_http)?;
    Ok(NoContent)
}
