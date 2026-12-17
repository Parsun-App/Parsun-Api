use app::features::procurement::purchases::{
    domain::exceptions::PurchaseError,
    reporting::application::{
        dto::model::{
            purchase_report_data::PurchaseReportData, purchase_report_filter::PurchaseReportFilter,
            purchase_report_row::PurchaseReportRow,
        },
        generate_purchases_report_pdf::{
            services::generate_purchases_report_pdf_use_case_impl::GeneratePurchasesReportPdfUseCaseImpl,
            use_case::generate_purchases_report_pdf_use_case::GeneratePurchasesReportPdfUseCase,
        },
        ports::out::{
            purchase_report_query_gateway::PurchaseReportQueryGateway,
            purchases_report_pdf_port::PurchasesReportPdfPort,
        },
    },
};
use uuid::Uuid;

#[derive(Clone)]
struct FakeQuery;

impl PurchaseReportQueryGateway for FakeQuery {
    async fn find(&self, id: Uuid) -> Result<PurchaseReportData, PurchaseError> {
        Err(PurchaseError::NotFound(id))
    }

    async fn find_all(&self, _filter: &PurchaseReportFilter) -> Result<Vec<PurchaseReportRow>, PurchaseError> {
        Ok(Vec::new())
    }
}

#[derive(Clone)]
struct RecordingPdf;

impl PurchasesReportPdfPort for RecordingPdf {
    fn generate_pdf(&self, _purchases: &[PurchaseReportRow], mode: &str) -> Result<Vec<u8>, PurchaseError> {
        Ok(format!("mode:{mode}").into_bytes())
    }
}

#[tokio::test]
async fn defaults_blank_mode_to_simple() {
    let use_case = GeneratePurchasesReportPdfUseCaseImpl::new(FakeQuery, RecordingPdf);
    let bytes = use_case
        .execute(PurchaseReportFilter::default(), "   ".into())
        .await
        .expect("pdf");
    assert_eq!(bytes, b"mode:simple");

    let bytes = use_case
        .execute(PurchaseReportFilter::default(), "DETAILED".into())
        .await
        .expect("pdf");
    assert_eq!(bytes, b"mode:DETAILED");
}
