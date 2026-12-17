use app::features::procurement::purchases::{
    domain::exceptions::PurchaseError,
    reporting::application::{
        dto::model::{
            purchase_report_data::PurchaseReportData, purchase_report_filter::PurchaseReportFilter,
            purchase_report_row::PurchaseReportRow,
        },
        generate_purchase_pdf::{
            services::generate_purchase_pdf_use_case_impl::GeneratePurchasePdfUseCaseImpl,
            use_case::generate_purchase_pdf_use_case::GeneratePurchasePdfUseCase,
        },
        ports::out::{purchase_pdf_port::PurchasePdfPort, purchase_report_query_gateway::PurchaseReportQueryGateway},
    },
};
use uuid::Uuid;

#[derive(Clone)]
struct FakeQuery(Uuid, PurchaseReportData);

impl PurchaseReportQueryGateway for FakeQuery {
    async fn find(&self, id: Uuid) -> Result<PurchaseReportData, PurchaseError> {
        if id == self.0 {
            Ok(self.1.clone())
        } else {
            Err(PurchaseError::NotFound(id))
        }
    }

    async fn find_all(&self, _filter: &PurchaseReportFilter) -> Result<Vec<PurchaseReportRow>, PurchaseError> {
        Ok(Vec::new())
    }
}

#[derive(Clone)]
struct FakePdf;

impl PurchasePdfPort for FakePdf {
    fn generate_pdf(&self, data: &PurchaseReportData) -> Result<Vec<u8>, PurchaseError> {
        Ok(format!("%PDF-{}", data.purchase_number).into_bytes())
    }
}

fn data(id: Uuid) -> PurchaseReportData {
    PurchaseReportData {
        id,
        purchase_number: "PUR-2026-00001".into(),
        supplier_name: "Proveedor".into(),
        supplier_rif: "J-12345678-9".into(),
        status: "DRAFT".into(),
        notes: None,
        cancelled_reason: None,
        created_at: String::new(),
        subtotal: 0.0,
        lines: Vec::new(),
    }
}

#[tokio::test]
async fn loads_purchase_and_delegates_to_pdf_port() {
    let id = Uuid::new_v4();
    let use_case = GeneratePurchasePdfUseCaseImpl::new(FakeQuery(id, data(id)), FakePdf);
    let bytes = use_case.execute(id).await.expect("pdf");
    assert_eq!(bytes, b"%PDF-PUR-2026-00001");

    let error = use_case.execute(Uuid::new_v4()).await.expect_err("missing");
    assert!(matches!(error, PurchaseError::NotFound(_)));
}
