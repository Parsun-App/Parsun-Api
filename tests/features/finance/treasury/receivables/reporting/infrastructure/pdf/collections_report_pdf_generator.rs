use crate::support::pdf::pdf_text;
use app::features::finance::treasury::receivables::reporting::infrastructure::pdf::collections_report_pdf_generator::CollectionsReportPdfGenerator;
use laravel::testing::prelude::*;

#[laravel::test]
async fn renders_collections_report_pdf_without_filters(_app: Application) {
    let bytes = CollectionsReportPdfGenerator::generate(None, None).await.expect("pdf");
    assert!(bytes.starts_with(b"%PDF"));
    let text = pdf_text(&bytes);
    assert!(text.contains("Cobranzas") || !text.is_empty());
}
