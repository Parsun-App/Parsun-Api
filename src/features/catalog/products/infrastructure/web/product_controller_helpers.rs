use crate::features::catalog::products::application::create::request::CreateProductRequest;
use crate::features::catalog::products::application::create::use_case::CreateProductUseCase;
use crate::features::catalog::products::application::delete::use_case::DeleteProductUseCase;
pub use crate::features::catalog::products::application::dto::request::product_photo_request::UploadProductPhotoRequest;
use crate::features::catalog::products::application::dto::request::{ListLowStockQuery, ListProductsQuery};
use crate::features::catalog::products::application::dto::response::{ProductDetailResponse, ProductListResponse};
use crate::features::catalog::products::application::photos::use_case::{
    RemoveProductPhotoUseCase, UploadProductPhotoUseCase,
};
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
use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent, UploadedFile};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: ProductError) -> laravel::Error {
    let status = match &error {
        ProductError::NotFound(_) => 404,
        ProductError::CategoryNotFound(_) => 404,
        ProductError::PriceTypeNotFound(_) => 404,
        ProductError::CustomerNotFound(_) => 404,
        ProductError::Validation(_) => 400,
        ProductError::Forbidden(_) => 403,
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

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            ProductError::Validation(format!("Invalid product id: {raw}")),
        )
    })
}

pub(crate) fn repository() -> PostgresProductRepository {
    PostgresProductRepository::new()
}

pub(crate) fn storage() -> LocalProductFileStorageGatewayAdapter {
    LocalProductFileStorageGatewayAdapter::new()
}
