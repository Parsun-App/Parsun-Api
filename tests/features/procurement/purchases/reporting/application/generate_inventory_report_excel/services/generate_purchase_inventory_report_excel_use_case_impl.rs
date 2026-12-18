use app::features::procurement::purchases::{
    domain::exceptions::PurchaseError,
    reporting::application::{
        dto::model::{
            purchase_inventory_report_data::{PurchaseInventoryReportData, PurchaseInventoryReportTotals},
            purchase_inventory_report_filter::{PurchaseInventoryGroupBy, PurchaseInventoryReportFilter},
        },
        generate_inventory_report_excel::{
            services::generate_purchase_inventory_report_excel_use_case_impl::GeneratePurchaseInventoryReportExcelUseCaseImpl,
            use_case::generate_purchase_inventory_report_excel_use_case::GeneratePurchaseInventoryReportExcelUseCase,
        },
        ports::out::{
            purchase_inventory_report_excel_port::PurchaseInventoryReportExcelPort,
            purchase_inventory_report_query_gateway::PurchaseInventoryReportQueryGateway,
        },
    },
};

#[derive(Clone)]
struct FakeQuery;

impl PurchaseInventoryReportQueryGateway for FakeQuery {
    async fn find(&self, filter: &PurchaseInventoryReportFilter) -> Result<PurchaseInventoryReportData, PurchaseError> {
        assert_eq!(filter.search, "harina");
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
struct FakeExcel;

impl PurchaseInventoryReportExcelPort for FakeExcel {
    fn generate_excel(
        &self,
        _data: &PurchaseInventoryReportData,
        _group_by: PurchaseInventoryGroupBy,
    ) -> Result<Vec<u8>, PurchaseError> {
        Ok(b"PK-excel".to_vec())
    }
}

#[tokio::test]
async fn delegates_filtered_query_to_excel_port() {
    let use_case = GeneratePurchaseInventoryReportExcelUseCaseImpl::new(FakeQuery, FakeExcel);
    let bytes = use_case
        .execute(PurchaseInventoryReportFilter::new(
            Vec::new(),
            Vec::new(),
            Some(" harina ".into()),
        ))
        .await
        .expect("excel");
    assert_eq!(bytes, b"PK-excel");
}
