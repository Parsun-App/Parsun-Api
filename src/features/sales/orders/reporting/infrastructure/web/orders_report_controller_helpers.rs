use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;
pub use crate::features::sales::orders::reporting::application::dto::model::order_report_query::OrdersReportPdfQuery;
use crate::features::sales::orders::domain::exceptions::OrderError;
use crate::features::sales::orders::reporting::application::generate_order_pdf::services::generate_order_pdf_use_case_impl::GenerateOrderPdfUseCaseImpl;
use crate::features::sales::orders::reporting::application::generate_order_pdf::use_case::generate_order_pdf_use_case::GenerateOrderPdfUseCase;
use crate::features::sales::orders::reporting::application::generate_orders_report_pdf::services::generate_orders_report_pdf_use_case_impl::GenerateOrdersReportPdfUseCaseImpl;
use crate::features::sales::orders::reporting::application::generate_orders_report_pdf::use_case::generate_orders_report_pdf_use_case::GenerateOrdersReportPdfUseCase;
use crate::features::sales::orders::reporting::infrastructure::config;
use crate::shared::infrastructure::report::messages::file_name;
use crate::shared::infrastructure::security::JwtUser;

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, OrderError::Validation(format!("Invalid order id: {raw}")))
    })
}
