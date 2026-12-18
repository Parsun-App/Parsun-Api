use crate::features::partners::suppliers::application::delete::use_case::delete_supplier_use_case::DeleteSupplierUseCase;
pub use crate::features::partners::suppliers::application::dto::query::supplier_query::ListSuppliersQuery;
use crate::features::partners::suppliers::application::dto::response::supplier_create_response::SupplierCreateResponse;
use crate::features::partners::suppliers::application::dto::response::supplier_detail_response::SupplierDetailResponse;
use crate::features::partners::suppliers::application::dto::response::supplier_list_response::SupplierListResponse;
use crate::features::partners::suppliers::application::queries::use_case::get_supplier_use_case::GetSupplierUseCase;
use crate::features::partners::suppliers::application::queries::use_case::list_suppliers_use_case::{
    ListSuppliersCommand, ListSuppliersUseCase,
};
use crate::features::partners::suppliers::application::register::request::create_supplier_request::CreateSupplierRequest;
use crate::features::partners::suppliers::application::register::use_case::register_supplier_use_case::RegisterSupplierUseCase;
use crate::features::partners::suppliers::application::update::request::update_supplier_request::UpdateSupplierRequest;
use crate::features::partners::suppliers::application::update::use_case::update_supplier_use_case::UpdateSupplierUseCase;
use crate::features::partners::suppliers::domain::entity::supplier::SupplierError;
use crate::features::partners::suppliers::infrastructure::persistence::adapters::postgres_supplier_repository::PostgresSupplierRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: SupplierError) -> laravel::Error {
    let status = match &error {
        SupplierError::NotFound(_) => 404,
        SupplierError::HasAssociatedRecords(_) => 409,
        SupplierError::Validation(_) => 400,
        SupplierError::Forbidden(_) => 403,
        SupplierError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            SupplierError::Validation(format!("Invalid Supplier ID format: {raw}")),
        )
    })
}
