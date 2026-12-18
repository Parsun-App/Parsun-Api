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

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, QuoteError::Validation(format!("Invalid quote id: {raw}")))
    })
}
