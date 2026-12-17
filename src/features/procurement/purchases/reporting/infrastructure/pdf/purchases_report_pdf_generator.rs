use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_report_row::PurchaseReportRow;
use crate::features::procurement::purchases::reporting::application::ports::out::purchases_report_pdf_port::PurchasesReportPdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column};

#[derive(Clone, Default)]
pub struct PurchasesReportPdfGenerator;
impl PurchasesReportPdfGenerator { pub fn new() -> Self { Self } }

fn status_label(status: &str) -> String {
    match status {
        "DRAFT" => messages::text("procurement.purchases.reports.draft").to_owned(),
        "MANUFACTURING" => messages::text("procurement.purchases.reports.manufacturing").to_owned(),
        "SENT" => messages::text("procurement.purchases.reports.sent").to_owned(),
        "RECEIVING" => messages::text("procurement.purchases.reports.receiving").to_owned(),
        "CONFIRMED" => messages::text("procurement.purchases.reports.confirmed").to_owned(),
        "CANCELLED" => messages::text("procurement.purchases.reports.cancelled").to_owned(),
        other => other.to_owned(),
    }
}

impl PurchasesReportPdfPort for PurchasesReportPdfGenerator {
    fn generate_pdf(&self, purchases: &[PurchaseReportRow], mode: &str) -> Result<Vec<u8>, PurchaseError> {
        let detailed = mode.eq_ignore_ascii_case("detailed");
        let columns = if detailed {
            vec![
                Column::new(messages::text("procurement.purchases.reports.purchaseNoLabel"), 3.0, Align::Left),
                Column::new(messages::text("procurement.purchases.reports.supplierLabel"), 3.0, Align::Left),
                Column::new(messages::text("procurement.purchases.reports.status"), 2.0, Align::Center),
                Column::new(messages::text("procurement.purchases.reports.total"), 2.0, Align::Right),
                Column::new(messages::text("procurement.purchases.reports.dateLabel"), 2.0, Align::Center),
            ]
        } else {
            vec![
                Column::new(messages::text("procurement.purchases.reports.purchaseNoLabel"), 3.0, Align::Left),
                Column::new(messages::text("procurement.purchases.reports.supplierLabel"), 3.0, Align::Left),
                Column::new(messages::text("procurement.purchases.reports.total"), 2.0, Align::Right),
                Column::new(messages::text("procurement.purchases.reports.dateLabel"), 2.0, Align::Center),
            ]
        };
        let rows: Vec<Vec<String>> = purchases.iter().map(|purchase| {
            let total = format!("${}", messages::decimal_es(purchase.subtotal, 2));
            let date = messages::datetime_dd_mm_yyyy(&purchase.created_at);
            if detailed {
                vec![
                    purchase.purchase_number.clone(),
                    purchase.supplier_name.clone(),
                    status_label(&purchase.status),
                    total,
                    date,
                ]
            } else {
                vec![
                    purchase.purchase_number.clone(),
                    purchase.supplier_name.clone(),
                    total,
                    date,
                ]
            }
        }).collect();
        let draft = purchases.iter().filter(|p| p.status == "DRAFT").count() as i64;
        let confirmed = purchases.iter().filter(|p| p.status == "CONFIRMED").count() as i64;
        let cancelled = purchases.iter().filter(|p| p.status == "CANCELLED").count() as i64;
        let trailing = vec![
            format!("{}{}", messages::text("procurement.purchases.reports.totalPurchases"), purchases.len()),
            messages::format_counts(
                messages::text("procurement.purchases.reports.draftDConfirmedDCancelledD"),
                &[draft, confirmed, cancelled],
            ),
        ];
        let mode_label = if detailed {
            messages::text("procurement.purchases.reports.detailed")
        } else {
            messages::text("procurement.purchases.reports.simple")
        };
        let subtitle = format!(
            "{}{}{}{}{}{}{}{}",
            messages::text("procurement.purchases.reports.generatedOn"),
            messages::today_dd_mm_yyyy(),
            messages::text("procurement.purchases.reports.mode"),
            mode_label,
            messages::text("procurement.purchases.reports.totalLabel"),
            purchases.len(),
            messages::text("procurement.purchases.reports.purchases"),
            ""
        );
        Ok(pdf::render_table(
            messages::text("procurement.purchases.reports.purchasesReport"),
            Some(&subtitle),
            &columns,
            &rows,
            &trailing,
        ))
    }
}
