use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_data::PurchaseInventoryReportData;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_filter::PurchaseInventoryGroupBy;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_inventory_report_excel_port::PurchaseInventoryReportExcelPort;
use rust_xlsxwriter::FormatAlign;

use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::xlsx;

#[derive(Clone, Default)]
pub struct PurchaseInventoryReportExcelGenerator;

impl PurchaseInventoryReportExcelGenerator {
    pub fn new() -> Self {
        Self
    }
}

fn product_label(code: &str, name: &str, category: &str) -> String {
    let base = if code.trim().is_empty() {
        name.to_owned()
    } else {
        format!("{} · {}", code.trim(), name.trim())
    };
    if category.trim().is_empty() {
        base
    } else {
        format!("{base} ({})", category.trim())
    }
}

impl PurchaseInventoryReportExcelPort for PurchaseInventoryReportExcelGenerator {
    fn generate_excel(
        &self,
        data: &PurchaseInventoryReportData,
        group_by: PurchaseInventoryGroupBy,
    ) -> Result<Vec<u8>, PurchaseError> {
        let headers = [
            messages::text("procurement.purchases.reports.invProduct"),
            messages::text("procurement.purchases.reports.invWarehouse"),
            messages::text("procurement.purchases.reports.invStock"),
            messages::text("procurement.purchases.reports.invMinimum"),
            messages::text("procurement.purchases.reports.invManufacturing"),
            messages::text("procurement.purchases.reports.invSent"),
            messages::text("procurement.purchases.reports.invReceiving"),
            messages::text("procurement.purchases.reports.invConfirmed"),
            messages::text("procurement.purchases.reports.invReturned"),
        ];
        let mut rows: Vec<&crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_row::PurchaseInventoryReportRow> =
            data.rows.iter().collect();
        match group_by {
            PurchaseInventoryGroupBy::Warehouse => rows.sort_by_cached_key(|row| {
                (
                    row.warehouse_name.to_lowercase(),
                    row.category_name.to_lowercase(),
                    row.product_name.to_lowercase(),
                    row.product_code.to_lowercase(),
                )
            }),
            PurchaseInventoryGroupBy::Product => rows.sort_by_cached_key(|row| {
                (
                    row.category_name.to_lowercase(),
                    row.product_name.to_lowercase(),
                    row.product_code.to_lowercase(),
                    row.warehouse_name.to_lowercase(),
                )
            }),
        }
        let body = rows
            .into_iter()
            .map(|row| {
                vec![
                    product_label(&row.product_code, &row.product_name, &row.category_name),
                    row.warehouse_name.clone(),
                    messages::decimal_es(row.stock, 2),
                    messages::decimal_es(row.minimum_stock, 2),
                    messages::decimal_es(row.manufacturing, 2),
                    messages::decimal_es(row.sent, 2),
                    messages::decimal_es(row.receiving, 2),
                    messages::decimal_es(row.confirmed, 2),
                    messages::decimal_es(row.returned, 2),
                ]
            })
            .collect::<Vec<_>>();
        Ok(xlsx::render_aligned(
            &headers,
            &body,
            &[
                FormatAlign::Left,
                FormatAlign::Left,
                FormatAlign::Right,
                FormatAlign::Right,
                FormatAlign::Right,
                FormatAlign::Right,
                FormatAlign::Right,
                FormatAlign::Right,
                FormatAlign::Right,
            ],
        ))
    }
}
