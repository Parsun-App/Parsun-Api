use crate::features::partners::customers::balance::reporting::application::dto::response::balance_movement_report_response::BalanceMovementReportResponse;
use crate::features::partners::customers::balance::reporting::application::ports::out::balance_movement_report_excel_port::BalanceMovementReportExcelPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::xlsx;

#[derive(Clone, Default)]
pub struct BalanceMovementReportExcelGenerator;

fn kind_label(kind: &str) -> String {
    let key = match kind.trim().to_uppercase().as_str() {
        "ADVANCED" => "partners.customers.reports.types.advance",
        "RETURNS" => "partners.customers.reports.types.returns",
        "PAYMENTS" => "partners.customers.reports.types.payments",
        "INVOICES" => "partners.customers.reports.types.invoices",
        "REFUND" => "partners.customers.reports.types.refund",
        "CREDIT_NOTE" => "partners.customers.reports.types.creditNote",
        "DEBIT_NOTE" => "partners.customers.reports.types.debitNote",
        "MANUAL" => "partners.customers.reports.types.manual",
        _ => "partners.customers.reports.types.other",
    };
    messages::text(key).to_owned()
}

impl BalanceMovementReportExcelGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl BalanceMovementReportExcelPort for BalanceMovementReportExcelGenerator {
    fn generate_excel(&self, items: &[BalanceMovementReportResponse]) -> Vec<u8> {
        let headers = [
            messages::text("partners.customers.reports.date"),
            messages::text("partners.customers.reports.customer"),
            messages::text("partners.customers.reports.type"),
            messages::text("partners.customers.reports.amount"),
            messages::text("partners.customers.reports.number"),
            messages::text("partners.customers.reports.reference"),
        ];
        let rows = items
            .iter()
            .map(|item| {
                vec![
                    item.created_at.clone().unwrap_or_else(|| "-".to_owned()),
                    item.customer_name.clone(),
                    kind_label(&item.kind),
                    messages::decimal_es(item.amount, 2),
                    item.number.clone().unwrap_or_else(|| "-".to_owned()),
                    item.reference_number.clone().unwrap_or_else(|| "-".to_owned()),
                ]
            })
            .collect::<Vec<_>>();
        xlsx::render(&headers, &rows)
    }
}
