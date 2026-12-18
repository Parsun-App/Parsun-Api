use app::features::procurement::purchases::{
    domain::exceptions::PurchaseError,
    reporting::application::{
        dto::model::{
            purchase_inventory_report_data::{PurchaseInventoryReportData, PurchaseInventoryReportTotals},
            purchase_inventory_report_filter::{PurchaseInventoryGroupBy, PurchaseInventoryReportFilter},
        },
        generate_inventory_report_pdf::{
            services::generate_purchase_inventory_report_pdf_use_case_impl::GeneratePurchaseInventoryReportPdfUseCaseImpl,
            use_case::generate_purchase_inventory_report_pdf_use_case::GeneratePurchaseInventoryReportPdfUseCase,
        },
        ports::out::{
            purchase_inventory_report_pdf_port::PurchaseInventoryReportPdfPort,
            purchase_inventory_report_query_gateway::PurchaseInventoryReportQueryGateway,
        },
    },
};

#[derive(Clone)]
struct FakeQuery;

impl PurchaseInventoryReportQueryGateway for FakeQuery {
    async fn find(
        &self,
        _filter: &PurchaseInventoryReportFilter,
    ) -> Result<PurchaseInventoryReportData, PurchaseError> {
        Ok(PurchaseInventoryReportData {
            rows: Vec::new(),
            totals: PurchaseInventoryReportTotals {
                stock: 0.0,
                minimum_stock: 0.0,
                manufacturing: 0.0,
                sent: 0.0,
                receiving: 0.0,
                confirmed: 0.0,
                returned: 0.0,
            },
        })
    }
}

#[derive(Clone)]
struct FakePdf;

impl PurchaseInventoryReportPdfPort for FakePdf {
    fn generate_pdf(
        &self,
        _data: &PurchaseInventoryReportData,
        _group_by: PurchaseInventoryGroupBy,
    ) -> Result<Vec<u8>, PurchaseError> {
        Ok(b"%PDF-fake".to_vec())
    }
}

#[tokio::test]
async fn delegates_filtered_query_to_pdf_port() {
    let use_case = GeneratePurchaseInventoryReportPdfUseCaseImpl::new(FakeQuery, FakePdf);
    let bytes = use_case
        .execute(PurchaseInventoryReportFilter::default())
        .await
        .expect("pdf");
    assert_eq!(bytes, b"%PDF-fake");
}
