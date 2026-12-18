use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;

pub use crate::features::sales::invoices::reporting::application::dto::model::sales_report_query::{
    SalesReportQuery, TopProductsReportQuery,
};
use crate::features::sales::invoices::reporting::application::generate_sales_report_excel::services::generate_sales_report_excel_use_case_impl::GenerateSalesReportExcelUseCaseImpl;
use crate::features::sales::invoices::reporting::application::generate_sales_report_excel::use_case::generate_sales_report_excel_use_case::GenerateSalesReportExcelUseCase;
use crate::features::sales::invoices::reporting::application::generate_sales_report_pdf::services::generate_sales_report_pdf_use_case_impl::GenerateSalesReportPdfUseCaseImpl;
use crate::features::sales::invoices::reporting::application::generate_sales_report_pdf::use_case::generate_sales_report_pdf_use_case::GenerateSalesReportPdfUseCase;
use crate::features::sales::invoices::reporting::application::generate_top_products_report_excel::services::generate_top_products_report_excel_use_case_impl::GenerateTopProductsReportExcelUseCaseImpl;
use crate::features::sales::invoices::reporting::application::generate_top_products_report_excel::use_case::generate_top_products_report_excel_use_case::GenerateTopProductsReportExcelUseCase;
use crate::features::sales::invoices::reporting::application::generate_top_products_report_pdf::services::generate_top_products_report_pdf_use_case_impl::GenerateTopProductsReportPdfUseCaseImpl;
use crate::features::sales::invoices::reporting::application::generate_top_products_report_pdf::use_case::generate_top_products_report_pdf_use_case::GenerateTopProductsReportPdfUseCase;
use crate::features::sales::invoices::reporting::infrastructure::config;
use crate::shared::infrastructure::report::messages::file_name;
use crate::shared::infrastructure::security::JwtUser;

pub async fn get_sales_report_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<SalesReportQuery>,
) -> laravel::Result<Download> {
    let use_case =
        GenerateSalesReportPdfUseCaseImpl::new(config::query_gateway(), config::sales_report_pdf_generator());
    let bytes = use_case.execute(query.into()).await?;
    Ok(Download::new(
        file_name("shared.reports.files.salesByCustomerReport", None, "pdf"),
        bytes,
    )
    .content_type("application/pdf"))
}

pub async fn get_sales_report_excel(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<SalesReportQuery>,
) -> laravel::Result<Download> {
    let use_case =
        GenerateSalesReportExcelUseCaseImpl::new(config::query_gateway(), config::sales_report_excel_generator());
    let bytes = use_case.execute(query.into()).await?;
    Ok(Download::new(
        file_name("shared.reports.files.salesByCustomerReport", None, "xlsx"),
        bytes,
    )
    .content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"))
}

pub async fn get_top_products_report_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<TopProductsReportQuery>,
) -> laravel::Result<Download> {
    let use_case =
        GenerateTopProductsReportPdfUseCaseImpl::new(config::query_gateway(), config::sales_report_pdf_generator());
    let bytes = use_case.execute(query.into()).await?;
    Ok(
        Download::new(file_name("shared.reports.files.topProductsReport", None, "pdf"), bytes)
            .content_type("application/pdf"),
    )
}

pub async fn get_top_products_report_excel(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<TopProductsReportQuery>,
) -> laravel::Result<Download> {
    let use_case =
        GenerateTopProductsReportExcelUseCaseImpl::new(config::query_gateway(), config::sales_report_excel_generator());
    let bytes = use_case.execute(query.into()).await?;
    Ok(
        Download::new(file_name("shared.reports.files.topProductsReport", None, "xlsx"), bytes)
            .content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
    )
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/sales/pdf", get_sales_report_pdf);
    route.get("/reports/sales/excel", get_sales_report_excel);
    route.get("/reports/sales/top-products/pdf", get_top_products_report_pdf);
    route.get("/reports/sales/top-products/excel", get_top_products_report_excel);
}
