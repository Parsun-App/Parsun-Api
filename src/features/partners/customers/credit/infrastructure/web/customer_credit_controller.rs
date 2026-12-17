use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::partners::customers::credit::application::dto::response::credit_status_response::CreditStatusResponse;
use crate::features::partners::customers::credit::application::dto::response::overdue_invoice_response::OverdueInvoiceResponse;
use crate::features::partners::customers::credit::application::exceptions::credit_limit_exceeded_exception::CreditError;
use crate::features::partners::customers::credit::application::overdue::use_case::get_overdue_invoices_use_case::GetOverdueInvoicesUseCase;
use crate::features::partners::customers::credit::application::status::use_case::get_customer_credit_status_use_case::GetCustomerCreditStatusUseCase;
use crate::features::partners::customers::credit::infrastructure::integration::local_credit_validation_gateway::LocalCreditValidationGateway;
use crate::shared::infrastructure::security::JwtUser;

fn to_http(error: CreditError) -> laravel::Error {
    let status = match &error {
        CreditError::CustomerNotFound(_) => 400,
        CreditError::CreditLimitExceeded(_) => 409,
        CreditError::Validation(_) => 400,
        CreditError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

fn parse_uuid(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, CreditError::Validation(format!("Invalid UUID: {raw}")))
    })
}

pub async fn get_credit_status(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(customer_id): Params<String>,
) -> laravel::Result<Json<CreditStatusResponse>> {
    let customer_id = parse_uuid(customer_id)?;
    let use_case = GetCustomerCreditStatusUseCase::new(LocalCreditValidationGateway::new());
    let response = use_case.execute(customer_id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_overdue_invoices(
    Authenticated(_user): Authenticated<JwtUser>,
) -> laravel::Result<Json<Vec<OverdueInvoiceResponse>>> {
    let use_case = GetOverdueInvoicesUseCase::new(LocalCreditValidationGateway::new());
    let response = use_case.execute().await.map_err(to_http)?;
    Ok(Json(response))
}
