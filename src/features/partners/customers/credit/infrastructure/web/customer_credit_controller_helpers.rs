use crate::features::partners::customers::credit::application::dto::response::credit_status_response::CreditStatusResponse;
use crate::features::partners::customers::credit::application::dto::response::overdue_invoice_response::OverdueInvoiceResponse;
use crate::features::partners::customers::credit::application::exceptions::credit_limit_exceeded_exception::CreditError;
use crate::features::partners::customers::credit::application::overdue::use_case::get_overdue_invoices_use_case::GetOverdueInvoicesUseCase;
use crate::features::partners::customers::credit::application::status::use_case::get_customer_credit_status_use_case::GetCustomerCreditStatusUseCase;
use crate::features::partners::customers::credit::infrastructure::integration::local_credit_validation_gateway::LocalCreditValidationGateway;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: CreditError) -> laravel::Error {
    let status = match &error {
        CreditError::CustomerNotFound(_) => 400,
        CreditError::CreditLimitExceeded(_) => 409,
        CreditError::Validation(_) => 400,
        CreditError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_uuid(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, CreditError::Validation(format!("Invalid UUID: {raw}")))
    })
}
