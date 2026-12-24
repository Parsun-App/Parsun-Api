use crate::features::partners::customers::balance::reporting::application::dto::response::balance_movement_report_response::BalanceMovementReportResponse;
use crate::features::partners::customers::balance::reporting::application::ports::out::balance_movement_report_pdf_port::BalanceMovementReportPdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column};

#[derive(Clone, Default)]
pub struct BalanceMovementReportPdfGenerator;

fn kind_key(kind: &str) -> &'static str {
    match kind.trim().to_uppercase().as_str() {
        "ADVANCED" => "partners.customers.reports.types.advance",
        "RETURNS" => "partners.customers.reports.types.returns",
        "PAYMENTS" => "partners.customers.reports.types.payments",
        "INVOICES" => "partners.customers.reports.types.invoices",
        "REFUND" => "partners.customers.reports.types.refund",
        "CREDIT_NOTE" => "partners.customers.reports.types.creditNote",
        "DEBIT_NOTE" => "partners.customers.reports.types.debitNote",
        "MANUAL" => "partners.customers.reports.types.manual",
        _ => "partners.customers.reports.types.other",
    }
}

impl BalanceMovementReportPdfGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl BalanceMovementReportPdfPort for BalanceMovementReportPdfGenerator {
    fn generate_pdf(&self, items: &[BalanceMovementReportResponse]) -> Vec<u8> {
        let columns = vec![
            Column::new(messages::text("partners.customers.reports.date"), 2.0, Align::Center),
            Column::new(messages::text("partners.customers.reports.customer"), 3.0, Align::Left),
            Column::new(messages::text("partners.customers.reports.type"), 2.0, Align::Center),
            Column::new(messages::text("partners.customers.reports.amount"), 1.8, Align::Right),
            Column::new(messages::text("partners.customers.reports.number"), 2.2, Align::Left),
            Column::new(messages::text("partners.customers.reports.reference"), 2.2, Align::Left),
        ];
        let rows = items
            .iter()
            .map(|item| {
                vec![
                    item.created_at
                        .as_deref()
                        .filter(|value| !value.trim().is_empty())
                        .map(messages::datetime_dd_mm_yyyy)
                        .unwrap_or_else(|| "-".to_owned()),
                    item.customer_name.clone(),
                    messages::text(kind_key(&item.kind)).to_owned(),
                    format!("${}", messages::decimal_es(item.amount, 2)),
                    item.number.clone().unwrap_or_else(|| "-".to_owned()),
                    item.reference_number.clone().unwrap_or_else(|| "-".to_owned()),
                ]
            })
            .collect::<Vec<_>>();
        let subtitle = format!(
            "{}{}",
            messages::text("partners.customers.reports.generatedOn"),
            messages::today_dd_mm_yyyy()
        );
        pdf::render_table(
            messages::text("partners.customers.reports.title"),
            Some(&subtitle),
            &columns,
            &rows,
            &[],
        )
    }
}
