use std::collections::{HashMap, HashSet};

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_data::PurchaseInventoryReportData;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_filter::PurchaseInventoryGroupBy;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_row::PurchaseInventoryReportRow;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_inventory_report_pdf_port::PurchaseInventoryReportPdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, TableSection};

#[derive(Clone, Default)]
pub struct PurchaseInventoryReportPdfGenerator;
impl PurchaseInventoryReportPdfGenerator {
    pub fn new() -> Self {
        Self
    }
}

fn number(value: f64) -> String {
    messages::decimal_es(value, 2)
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

fn warehouse_name(row: &PurchaseInventoryReportRow) -> String {
    if row.warehouse_name.trim().is_empty() {
        messages::text("inventory.warehouses.reports.withoutWarehouse").to_owned()
    } else {
        row.warehouse_name.clone()
    }
}

fn metric_row(row: &PurchaseInventoryReportRow) -> Vec<String> {
    vec![
        number(row.stock),
        number(row.minimum_stock),
        number(row.manufacturing),
        number(row.sent),
        number(row.receiving),
        number(row.confirmed),
        number(row.returned),
    ]
}

fn metric_total(
    stock: f64,
    minimum_stock: f64,
    manufacturing: f64,
    sent: f64,
    receiving: f64,
    confirmed: f64,
    returned: f64,
) -> Vec<String> {
    let mut row = vec![messages::text("procurement.purchases.reports.invTotal").to_owned()];
    row.push(number(stock));
    row.push(number(minimum_stock));
    row.push(number(manufacturing));
    row.push(number(sent));
    row.push(number(receiving));
    row.push(number(confirmed));
    row.push(number(returned));
    row
}

fn warehouse_sections(data: &PurchaseInventoryReportData) -> Vec<TableSection> {
    let mut groups: HashMap<String, Vec<&PurchaseInventoryReportRow>> = HashMap::new();
    for row in &data.rows {
        groups.entry(warehouse_name(row)).or_default().push(row);
    }
    let mut sections: Vec<(String, Vec<&PurchaseInventoryReportRow>)> = groups.into_iter().collect();
    sections.sort_by_cached_key(|(name, _)| name.to_lowercase());
    sections
        .into_iter()
        .map(|(title, mut rows)| {
            rows.sort_by_cached_key(|row| {
                (
                    row.category_name.to_lowercase(),
                    row.product_name.to_lowercase(),
                    row.product_code.to_lowercase(),
                )
            });
            let total = rows.iter().fold((0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0), |acc, row| {
                (
                    acc.0 + row.stock,
                    acc.1 + row.minimum_stock,
                    acc.2 + row.manufacturing,
                    acc.3 + row.sent,
                    acc.4 + row.receiving,
                    acc.5 + row.confirmed,
                    acc.6 + row.returned,
                )
            });
            let rows = rows
                .into_iter()
                .map(|row| {
                    let mut cells = vec![product_label(&row.product_code, &row.product_name, &row.category_name)];
                    cells.extend(metric_row(row));
                    cells
                })
                .collect();
            TableSection {
                title,
                rows,
                total: Some(metric_total(
                    total.0, total.1, total.2, total.3, total.4, total.5, total.6,
                )),
            }
        })
        .collect()
}

fn product_sections(data: &PurchaseInventoryReportData) -> Vec<TableSection> {
    data.groups()
        .into_iter()
        .map(|group| {
            let mut warehouses = group.warehouses;
            warehouses.sort_by_cached_key(|row| row.warehouse_name.to_lowercase());
            let rows = warehouses
                .iter()
                .map(|row| {
                    let mut cells = vec![warehouse_name(row)];
                    cells.extend(metric_row(row));
                    cells
                })
                .collect();
            TableSection {
                title: product_label(&group.product_code, &group.product_name, &group.category_name),
                rows,
                total: Some(metric_total(
                    group.stock,
                    group.minimum_stock,
                    group.manufacturing,
                    group.sent,
                    group.receiving,
                    group.confirmed,
                    group.returned,
                )),
            }
        })
        .collect()
}

fn metric_columns(first_header: &'static str, first_weight: f32) -> Vec<Column> {
    vec![
        Column::new(first_header, first_weight, Align::Left),
        Column::new(
            messages::text("procurement.purchases.reports.invStock"),
            1.5,
            Align::Right,
        ),
        Column::new(
            messages::text("procurement.purchases.reports.invMinimum"),
            1.5,
            Align::Right,
        ),
        Column::new(
            messages::text("procurement.purchases.reports.invManufacturing"),
            1.5,
            Align::Right,
        ),
        Column::new(
            messages::text("procurement.purchases.reports.invSent"),
            1.5,
            Align::Right,
        ),
        Column::new(
            messages::text("procurement.purchases.reports.invReceiving"),
            1.5,
            Align::Right,
        ),
        Column::new(
            messages::text("procurement.purchases.reports.invConfirmed"),
            1.5,
            Align::Right,
        ),
        Column::new(
            messages::text("procurement.purchases.reports.invReturned"),
            1.5,
            Align::Right,
        ),
    ]
}

impl PurchaseInventoryReportPdfPort for PurchaseInventoryReportPdfGenerator {
    fn generate_pdf(
        &self,
        data: &PurchaseInventoryReportData,
        group_by: PurchaseInventoryGroupBy,
    ) -> Result<Vec<u8>, PurchaseError> {
        let (columns, sections) = match group_by {
            PurchaseInventoryGroupBy::Warehouse => (
                metric_columns(messages::text("procurement.purchases.reports.invProduct"), 4.0),
                warehouse_sections(data),
            ),
            PurchaseInventoryGroupBy::Product => (
                metric_columns(messages::text("procurement.purchases.reports.invWarehouse"), 3.0),
                product_sections(data),
            ),
        };
        let product_count: HashSet<(&str, &str, &str)> = data
            .rows
            .iter()
            .map(|row| {
                (
                    row.product_code.as_str(),
                    row.product_name.as_str(),
                    row.category_name.as_str(),
                )
            })
            .collect();
        let trailing = vec![
            format!(
                "{}{} {}",
                messages::text("procurement.purchases.reports.invProductsLabel"),
                product_count.len(),
                messages::text("procurement.purchases.reports.invProductsSuffix").trim()
            ),
            format!(
                "{}{}{}",
                messages::text("procurement.purchases.reports.invRows"),
                data.rows.len(),
                messages::text("procurement.purchases.reports.invRowsSuffix")
            ),
            format!(
                "{} {} | {} {} | {} {}",
                messages::text("procurement.purchases.reports.invTotalStock").trim(),
                number(data.totals.stock),
                messages::text("procurement.purchases.reports.invTotalMinimum").trim(),
                number(data.totals.minimum_stock),
                messages::text("procurement.purchases.reports.invTotalPipeline").trim(),
                number(data.totals.manufacturing + data.totals.sent + data.totals.receiving)
            ),
        ];
        let subtitle = format!(
            "{}{}",
            messages::text("inventory.warehouses.reports.generatedOn"),
            messages::today_dd_mm_yyyy()
        );
        Ok(pdf::render_sectioned_table(
            &messages::text("procurement.purchases.reports.invReportTitle"),
            Some(&subtitle),
            &columns,
            &sections,
            &trailing,
        ))
    }
}
