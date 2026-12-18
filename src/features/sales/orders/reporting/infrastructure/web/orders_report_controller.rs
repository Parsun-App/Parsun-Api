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

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            OrderError::Validation(format!("Invalid order id: {raw}")),
        )
    })
}

pub async fn get_order_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Download> {
    let id = parse_id(id)?;
    let use_case = GenerateOrderPdfUseCaseImpl::new(config::query_gateway(), config::order_pdf_generator());
    let bytes = use_case.execute(id).await?.ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(404, OrderError::NotFound(id))
    })?;
    Ok(Download::new(file_name("shared.reports.files.orderDocument", Some(&id.to_string()), "pdf"), bytes)
        .content_type("application/pdf"))
}

pub async fn get_orders_report_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<OrdersReportPdfQuery>,
) -> laravel::Result<Download> {
    let use_case = GenerateOrdersReportPdfUseCaseImpl::new(config::query_gateway(), config::order_pdf_generator());
    let bytes = use_case.execute(query.into()).await?;
    Ok(Download::new(
        file_name(
            "shared.reports.files.ordersReport",
            Some(&laravel::time::today().to_string().replace('/', "-")),
            "pdf",
        ),
        bytes,
    )
    .content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/orders/{id}/pdf", get_order_pdf);
    route.get("/reports/orders/pdf", get_orders_report_pdf);
}
