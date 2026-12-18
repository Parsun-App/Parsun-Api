use laravel::auth::Authenticated;
use laravel::http::{Created, Json};
use laravel::prelude::*;
use uuid::Uuid;
use crate::features::partners::customers::balance::application::advance::request::create_advance_request::CreateAdvanceRequest;
use crate::features::partners::customers::balance::application::advance::use_case::create_customer_advance_use_case::CreateCustomerAdvanceUseCase;
use crate::features::partners::customers::balance::application::dto::response::balance_transaction_response::BalanceTransactionResponse;
use crate::features::partners::customers::balance::application::dto::response::customer_balance_response::CustomerBalanceResponse;
use crate::features::partners::customers::balance::application::get::use_case::get_customer_balance_use_case::GetCustomerBalanceUseCase;
use crate::features::partners::customers::balance::application::refund::request::create_refund_request::CreateRefundRequest;
use crate::features::partners::customers::balance::application::refund::use_case::refund_customer_balance_use_case::RefundCustomerBalanceUseCase;
use crate::features::partners::customers::balance::application::services::balance_input;
use crate::features::partners::customers::balance::domain::entity::customer_balance::BalanceError;
use crate::features::partners::customers::balance::infrastructure::persistence::adapters::customer_balance_repository_adapter::CustomerBalanceRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;
pub use crate::features::partners::customers::balance::application::dto::query::customer_balance_query::{GetTransactionsQuery};

pub(crate) fn to_http(error: BalanceError) -> laravel::Error {
    let status = match &error {
        BalanceError::NotFound(_) => 409,
        BalanceError::Validation(_) => 400,
        BalanceError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_uuid(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, BalanceError::Validation(format!("Invalid UUID: {raw}")))
    })
}
