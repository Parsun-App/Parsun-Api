use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_filter::PurchaseInventoryReportFilter;
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_excel::use_case::generate_purchase_inventory_report_excel_use_case::GeneratePurchaseInventoryReportExcelUseCase;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_inventory_report_excel_port::PurchaseInventoryReportExcelPort;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_inventory_report_query_gateway::PurchaseInventoryReportQueryGateway;

pub struct GeneratePurchaseInventoryReportExcelUseCaseImpl<Q, E> {
    query: Q,
    excel: E,
}

impl<Q, E> GeneratePurchaseInventoryReportExcelUseCaseImpl<Q, E> {
    pub fn new(query: Q, excel: E) -> Self {
        Self { query, excel }
    }
}

impl<Q, E> GeneratePurchaseInventoryReportExcelUseCase for GeneratePurchaseInventoryReportExcelUseCaseImpl<Q, E>
where
    Q: PurchaseInventoryReportQueryGateway,
    E: PurchaseInventoryReportExcelPort,
{
    async fn execute(
        &self,
        filter: PurchaseInventoryReportFilter,
    ) -> Result<Vec<u8>, PurchaseError> {
        let group_by = filter.group_by;
        let data = self.query.find(&filter).await?;
        self.excel.generate_excel(&data, group_by)
    }
}
