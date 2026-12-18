use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;

pub use crate::features::sales::quotes::reporting::application::dto::model::quote_report_query::QuotesReportPdfQuery;
use crate::features::sales::quotes::domain::exceptions::QuoteError;
use crate::features::sales::quotes::reporting::application::generate_quote_pdf::services::generate_quote_pdf_use_case_impl::GenerateQuotePdfUseCaseImpl;
use crate::features::sales::quotes::reporting::application::generate_quote_pdf::use_case::generate_quote_pdf_use_case::GenerateQuotePdfUseCase;
use crate::features::sales::quotes::reporting::application::generate_quotes_report_pdf::services::generate_quotes_report_pdf_use_case_impl::GenerateQuotesReportPdfUseCaseImpl;
use crate::features::sales::quotes::reporting::application::generate_quotes_report_pdf::use_case::generate_quotes_report_pdf_use_case::GenerateQuotesReportPdfUseCase;
use crate::features::sales::quotes::reporting::infrastructure::config;
use crate::shared::infrastructure::report::messages::file_name;
use crate::shared::infrastructure::security::JwtUser;

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            QuoteError::Validation(format!("Invalid quote id: {raw}")),
        )
    })
}

pub async fn get_quote_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Download> {
    let id = parse_id(id)?;
    let use_case = GenerateQuotePdfUseCaseImpl::new(config::query_gateway(), config::quote_pdf_generator());
    let bytes = use_case.execute(id).await?.ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(404, QuoteError::NotFound(id))
    })?;
    Ok(Download::new(file_name("shared.reports.files.quoteDocument", Some(&id.to_string()), "pdf"), bytes)
        .content_type("application/pdf"))
}

pub async fn get_quotes_report_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<QuotesReportPdfQuery>,
) -> laravel::Result<Download> {
    let use_case = GenerateQuotesReportPdfUseCaseImpl::new(config::query_gateway(), config::quote_pdf_generator());
    let bytes = use_case.execute(query.into()).await?;
    Ok(Download::new(
        file_name(
            "shared.reports.files.quotesReport",
            Some(&laravel::time::today().to_string().replace('/', "-")),
            "pdf",
        ),
        bytes,
    )
    .content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/quotes/{id}/pdf", get_quote_pdf);
    route.get("/reports/quotes/pdf", get_quotes_report_pdf);
}
