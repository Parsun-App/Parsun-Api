use crate::features::sales::quotes::application::cancel::request::cancel_quote_request::CancelQuoteRequest;
use crate::features::sales::quotes::application::cancel::use_case::cancel_quote_use_case::CancelQuoteUseCase;
use crate::features::sales::quotes::application::convert_to_invoice::request::convert_quote_to_invoice_request::ConvertQuoteToInvoiceRequest;
use crate::features::sales::quotes::application::convert_to_invoice::response::quote_converted_to_invoice_response::QuoteConvertedToInvoiceResponse;
use crate::features::sales::quotes::application::convert_to_invoice::use_case::convert_quote_to_invoice_use_case::ConvertQuoteToInvoiceUseCase;
use crate::features::sales::quotes::application::convert_to_order::response::quote_converted_to_order_response::QuoteConvertedToOrderResponse;
use crate::features::sales::quotes::application::convert_to_order::use_case::convert_quote_to_order_use_case::ConvertQuoteToOrderUseCase;
use crate::features::sales::quotes::application::create::request::create_quote_request::CreateQuoteRequest;
use crate::features::sales::quotes::application::create::use_case::create_quote_use_case::CreateQuoteUseCase;
use crate::features::sales::quotes::application::delete::use_case::delete_quote_use_case::DeleteQuoteUseCase;
pub use crate::features::sales::quotes::application::dto::query::quote_queries::{
    ListQuotesQuery, QuoteWarehousesQuery,
};
use crate::features::sales::quotes::application::dto::response::quote_detail_response::QuoteDetailResponse;
use crate::features::sales::quotes::application::dto::response::quote_list_response::QuoteListResponse;
use crate::features::sales::quotes::application::dto::response::quote_warehouse_response::QuoteWarehouseResponse;
use crate::features::sales::quotes::application::get::use_case::get_quote_by_id_use_case::GetQuoteByIdUseCase;
use crate::features::sales::quotes::application::list::use_case::get_quotes_use_case::GetQuotesUseCase;
use crate::features::sales::quotes::application::update::request::update_quote_request::UpdateQuoteRequest;
use crate::features::sales::quotes::application::update::use_case::update_quote_use_case::UpdateQuoteUseCase;
use crate::features::sales::quotes::application::warehouses::use_case::get_warehouses_for_quote_use_case::GetWarehousesForQuoteUseCase;
use crate::features::sales::quotes::domain::exceptions::QuoteError;
use crate::features::sales::quotes::infrastructure::persistence::adapters::postgres_quote_repository_adapter::PostgresQuoteRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: QuoteError) -> laravel::Error {
    let status = match &error {
        QuoteError::NotFound(_) => 404,
        QuoteError::State(_) => 409,
        QuoteError::Validation(_) => 400,
        QuoteError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, QuoteError::Validation(format!("Invalid quote id: {raw}")))
    })
}

pub(crate) fn repository() -> PostgresQuoteRepositoryAdapter {
    PostgresQuoteRepositoryAdapter::new()
}
