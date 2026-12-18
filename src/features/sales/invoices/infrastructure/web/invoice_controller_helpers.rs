use crate::features::sales::invoices::application::cancel::request::cancel_invoice_request::CancelInvoiceRequest;
use crate::features::sales::invoices::application::cancel::use_case::cancel_invoice_use_case::CancelInvoiceUseCase;
use crate::features::sales::invoices::application::confirm::request::confirm_invoice_request::ConfirmInvoiceRequest;
use crate::features::sales::invoices::application::confirm::use_case::confirm_invoice_use_case::ConfirmInvoiceUseCase;
use crate::features::sales::invoices::application::create::request::create_invoice_request::CreateInvoiceRequest;
use crate::features::sales::invoices::application::create::use_case::create_invoice_use_case::CreateInvoiceUseCase;
use crate::features::sales::invoices::application::delete::use_case::delete_invoice_use_case::DeleteInvoiceUseCase;
pub use crate::features::sales::invoices::application::dto::query::invoice_query::ListInvoicesQuery;
use crate::features::sales::invoices::application::dto::response::invoice_detail_response::InvoiceDetailResponse;
use crate::features::sales::invoices::application::dto::response::invoice_list_response::InvoiceListResponse;
use crate::features::sales::invoices::application::duplicate::request::duplicate_invoice_request::DuplicateInvoiceRequest;
use crate::features::sales::invoices::application::duplicate::use_case::duplicate_invoice_use_case::DuplicateInvoiceUseCase;
use crate::features::sales::invoices::application::get::use_case::get_invoice_by_id_use_case::GetInvoiceByIdUseCase;
use crate::features::sales::invoices::application::list::use_case::get_invoices_use_case::GetInvoicesUseCase;
use crate::features::sales::invoices::application::update::request::update_invoice_request::UpdateInvoiceRequest;
use crate::features::sales::invoices::application::update::use_case::update_invoice_use_case::UpdateInvoiceUseCase;
use crate::features::sales::invoices::domain::exceptions::InvoiceError;
use crate::features::sales::invoices::infrastructure::persistence::adapters::invoice_repository_adapter::InvoiceRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: InvoiceError) -> laravel::Error {
    let status = match &error {
        InvoiceError::NotFound(_) => 404,
        InvoiceError::InvalidState(_) => 409,
        InvoiceError::Validation(_) => 400,
        InvoiceError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            InvoiceError::Validation(format!("Invalid invoice id: {raw}")),
        )
    })
}

pub(crate) fn repository() -> InvoiceRepositoryAdapter {
    InvoiceRepositoryAdapter::new()
}
