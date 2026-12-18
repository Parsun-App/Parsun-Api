use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;

pub use crate::features::sales::invoices::reporting::application::dto::model::invoice_report_query::InvoicesReportPdfQuery;
use crate::features::sales::invoices::domain::exceptions::InvoiceError;
use crate::features::sales::invoices::reporting::application::generate_invoice_pdf::services::generate_invoice_pdf_use_case_impl::GenerateInvoicePdfUseCaseImpl;
use crate::features::sales::invoices::reporting::application::generate_invoice_pdf::use_case::generate_invoice_pdf_use_case::GenerateInvoicePdfUseCase;
use crate::features::sales::invoices::reporting::application::generate_invoices_report_pdf::services::generate_invoices_report_pdf_use_case_impl::GenerateInvoicesReportPdfUseCaseImpl;
use crate::features::sales::invoices::reporting::application::generate_invoices_report_pdf::use_case::generate_invoices_report_pdf_use_case::GenerateInvoicesReportPdfUseCase;
use crate::features::sales::invoices::reporting::infrastructure::config;
use crate::shared::infrastructure::report::messages::file_name;
use crate::shared::infrastructure::security::JwtUser;

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            InvoiceError::Validation(format!("Invalid invoice id: {raw}")),
        )
    })
}

pub async fn get_invoice_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Download> {
    let id = parse_id(id)?;
    let use_case = GenerateInvoicePdfUseCaseImpl::new(
        config::query_gateway(),
        config::invoice_pdf_generator(),
    );
    let bytes = use_case
        .execute(id)
        .await?
        .ok_or_else(|| {
            crate::shared::infrastructure::i18n::http_error(404, InvoiceError::NotFound(id))
        })?;
    Ok(Download::new(file_name("shared.reports.files.invoiceDocument", Some(&id.to_string()), "pdf"), bytes)
        .content_type("application/pdf"))
}

pub async fn get_invoices_report_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<InvoicesReportPdfQuery>,
) -> laravel::Result<Download> {
    let use_case = GenerateInvoicesReportPdfUseCaseImpl::new(
        config::query_gateway(),
        config::invoice_pdf_generator(),
    );
    let bytes = use_case.execute(query.into()).await?;
    Ok(Download::new(
        file_name(
            "shared.reports.files.invoicesReport",
            Some(&laravel::time::today().to_string().replace('/', "-")),
            "pdf",
        ),
        bytes,
    )
    .content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/invoices/{id}/pdf", get_invoice_pdf);
    route.get("/reports/invoices/pdf", get_invoices_report_pdf);
}
