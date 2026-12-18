use crate::features::sales::orders::application::cancel::request::cancel_order_request::CancelOrderRequest;
use crate::features::sales::orders::application::cancel::use_case::cancel_order_use_case::CancelOrderUseCase;
use crate::features::sales::orders::application::confirm::use_case::confirm_order_use_case::ConfirmOrderUseCase;
use crate::features::sales::orders::application::convert_to_invoice::request::convert_to_invoice_request::ConvertToInvoiceRequest;
use crate::features::sales::orders::application::convert_to_invoice::response::convert_to_invoice_response::ConvertToInvoiceResponse;
use crate::features::sales::orders::application::convert_to_invoice::use_case::convert_to_invoice_use_case::ConvertToInvoiceUseCase;
use crate::features::sales::orders::application::create::request::create_order_request::CreateOrderRequest;
use crate::features::sales::orders::application::create::use_case::create_order_use_case::CreateOrderUseCase;
use crate::features::sales::orders::application::delete::use_case::delete_order_use_case::DeleteOrderUseCase;
pub use crate::features::sales::orders::application::dto::query::order_query::ListOrdersQuery;
use crate::features::sales::orders::application::dto::response::order_detail_response::OrderDetailResponse;
use crate::features::sales::orders::application::dto::response::order_list_response::OrderListResponse;
use crate::features::sales::orders::application::get::use_case::get_order_by_id_use_case::GetOrderByIdUseCase;
use crate::features::sales::orders::application::list::use_case::get_orders_use_case::GetOrdersUseCase;
use crate::features::sales::orders::application::update::request::update_order_request::UpdateOrderRequest;
use crate::features::sales::orders::application::update::use_case::update_order_use_case::UpdateOrderUseCase;
use crate::features::sales::orders::domain::exceptions::OrderError;
use crate::features::sales::orders::infrastructure::persistence::adapters::order_repository_adapter::OrderRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: OrderError) -> laravel::Error {
    let status = match &error {
        OrderError::NotFound(_) => 404,
        OrderError::InvalidState(_) => 409,
        OrderError::Validation(_) => 400,
        OrderError::CannotDelete(_, _) => 409,
        OrderError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, OrderError::Validation(format!("Invalid order id: {raw}")))
    })
}

pub(crate) fn repository() -> OrderRepositoryAdapter {
    OrderRepositoryAdapter::new()
}
