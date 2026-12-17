use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_data::PurchaseInventoryReportData;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_inventory_report_pdf_port::PurchaseInventoryReportPdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column};

#[derive(Clone, Default)]
pub struct PurchaseInventoryReportPdfGenerator;
impl PurchaseInventoryReportPdfGenerator { pub fn new() -> Self { Self } }

impl PurchaseInventoryReportPdfPort for PurchaseInventoryReportPdfGenerator {
    fn generate_pdf(&self, data: &PurchaseInventoryReportData) -> Result<Vec<u8>, PurchaseError> {
        let groups = data.groups();
        let columns = vec![
            Column::new(messages::text("procurement.purchases.reports.invProduct"), 4.0, Align::Left),
            Column::new(messages::text("procurement.purchases.reports.invWarehouse"), 2.5, Align::Left),
            Column::new(messages::text("procurement.purchases.reports.invStock"), 1.5, Align::Right),
            Column::new(messages::text("procurement.purchases.reports.invMinimum"), 1.5, Align::Right),
            Column::new(messages::text("procurement.purchases.reports.invManufacturing"), 1.5, Align::Right),
            Column::new(messages::text("procurement.purchases.reports.invSent"), 1.5, Align::Right),
            Column::new(messages::text("procurement.purchases.reports.invReceiving"), 1.5, Align::Right),
            Column::new(messages::text("procurement.purchases.reports.invConfirmed"), 1.5, Align::Right),
            Column::new(messages::text("procurement.purchases.reports.invReturned"), 1.5, Align::Right),
        ];
        let mut rows = Vec::new();
        let (mut total_stock, mut total_min, mut pipeline) = (0.0f64, 0.0f64, 0.0f64);
        for group in &groups {
            let label = format!("{} - {} ({})", group.product_code, group.product_name, group.category_name);
            for row in &group.warehouses {
                rows.push(vec![
                    label.clone(),
                    row.warehouse_name.clone(),
                    format!("{}", messages::decimal_es(row.stock, 2)),
                    format!("{}", messages::decimal_es(row.minimum_stock, 2)),
                    format!("{}", messages::decimal_es(row.manufacturing, 2)),
                    format!("{}", messages::decimal_es(row.sent, 2)),
                    format!("{}", messages::decimal_es(row.receiving, 2)),
                    format!("{}", messages::decimal_es(row.confirmed, 2)),
                    format!("{}", messages::decimal_es(row.returned, 2)),
                ]);
            }
            total_stock += group.stock;
            total_min += group.minimum_stock;
            pipeline += group.manufacturing + group.sent + group.receiving;
        }
        let trailing = vec![
            format!("{}{} {}", messages::text("procurement.purchases.reports.invProductsLabel"), groups.len(), messages::text("procurement.purchases.reports.invProductsSuffix").trim()),
            format!("{}{}{}", messages::text("procurement.purchases.reports.invRows"), rows.len(), messages::text("procurement.purchases.reports.invRowsSuffix")),
            format!(
                "{} {} | {} {} | {} {}",
                messages::text("procurement.purchases.reports.invTotalStock").trim(),
                format!("{}", messages::decimal_es(total_stock, 2)),
                messages::text("procurement.purchases.reports.invTotalMinimum").trim(),
                format!("{}", messages::decimal_es(total_min, 2)),
                messages::text("procurement.purchases.reports.invTotalPipeline").trim(),
                format!("{}", messages::decimal_es(pipeline, 2))
            ),
        ];
        let subtitle = format!("{}{}", messages::text("inventory.warehouses.reports.generatedOn"), messages::today_dd_mm_yyyy());
        Ok(pdf::render_table(
            messages::text("procurement.purchases.reports.invReportTitle"),
            Some(&subtitle),
            &columns,
            &rows,
            &trailing,
        ))
    }
}
