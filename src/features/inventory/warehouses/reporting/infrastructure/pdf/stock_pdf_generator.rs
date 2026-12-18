use std::collections::HashMap;

use crate::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::StockGroupBy;
use crate::features::inventory::warehouses::reporting::application::dto::response::stock_report_response::StockReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::stock_pdf_port::StockPdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, TableSection};

#[derive(Clone, Default)]
pub struct StockPdfGenerator;
impl StockPdfGenerator {
    pub fn new() -> Self {
        Self
    }
}

fn money(value: f64) -> String {
    format!("$ {}", messages::decimal_es(value, 2))
}

fn line_total(item: &StockReportResponse) -> f64 {
    item.quantity * item.purchase_price
}

fn product_title(item: &StockReportResponse) -> String {
    let sku = item.sku.trim();
    let name = item.product_name.trim();
    let base = if sku.is_empty() {
        name.to_owned()
    } else {
        format!("{sku} · {name}")
    };
    if item.category_name.trim().is_empty() {
        base
    } else {
        format!("{base} ({})", item.category_name.trim())
    }
}

fn warehouse_name(item: &StockReportResponse) -> String {
    if item.warehouse_name.trim().is_empty() {
        messages::text("inventory.warehouses.reports.withoutWarehouse").to_owned()
    } else {
        item.warehouse_name.clone()
    }
}

fn product_key(item: &StockReportResponse) -> (String, String, String) {
    (
        item.sku.to_lowercase(),
        item.product_name.to_lowercase(),
        item.category_name.to_lowercase(),
    )
}

fn warehouse_sections(items: &[StockReportResponse]) -> Vec<TableSection> {
    let mut groups: HashMap<String, Vec<&StockReportResponse>> = HashMap::new();
    for item in items {
        groups.entry(warehouse_name(item)).or_default().push(item);
    }
    let mut sections: Vec<(String, Vec<&StockReportResponse>)> = groups.into_iter().collect();
    sections.sort_by_cached_key(|(name, _)| name.to_lowercase());
    sections
        .into_iter()
        .map(|(title, mut rows)| {
            rows.sort_by_cached_key(|item| {
                (
                    item.category_name.to_lowercase(),
                    item.product_name.to_lowercase(),
                    item.sku.to_lowercase(),
                )
            });
            let total_quantity: f64 = rows.iter().map(|item| item.quantity).sum();
            let total_value: f64 = rows.iter().map(|item| line_total(item)).sum();
            let rows = rows
                .into_iter()
                .map(|item| {
                    vec![
                        item.product_name.clone(),
                        item.sku.clone(),
                        item.category_name.clone(),
                        messages::decimal_es(item.quantity, 2),
                        money(item.purchase_price),
                        money(line_total(item)),
                    ]
                })
                .collect();
            TableSection {
                title,
                rows,
                total: Some(vec![
                    messages::text("inventory.warehouses.reports.total").to_owned(),
                    String::new(),
                    String::new(),
                    messages::decimal_es(total_quantity, 2),
                    String::new(),
                    money(total_value),
                ]),
            }
        })
        .collect()
}

fn product_sections(items: &[StockReportResponse]) -> Vec<TableSection> {
    let mut groups: HashMap<(String, String, String), Vec<&StockReportResponse>> = HashMap::new();
    for item in items {
        groups.entry(product_key(item)).or_default().push(item);
    }
    let mut sections: Vec<((String, String, String), Vec<&StockReportResponse>)> = groups.into_iter().collect();
    sections.sort_by_cached_key(|(key, _)| key.clone());
    sections
        .into_iter()
        .map(|(_, mut warehouses)| {
            warehouses.sort_by_cached_key(|item| item.warehouse_name.to_lowercase());
            let first = warehouses[0];
            let total: f64 = warehouses.iter().map(|item| item.quantity).sum();
            let total_value: f64 = warehouses.iter().map(|item| line_total(item)).sum();
            let rows = warehouses
                .iter()
                .map(|item| {
                    vec![
                        warehouse_name(item),
                        messages::decimal_es(item.quantity, 2),
                        money(item.purchase_price),
                        money(line_total(item)),
                    ]
                })
                .collect();
            TableSection {
                title: product_title(first),
                rows,
                total: Some(vec![
                    messages::text("inventory.warehouses.reports.total").to_owned(),
                    messages::decimal_es(total, 2),
                    String::new(),
                    money(total_value),
                ]),
            }
        })
        .collect()
}

impl StockPdfPort for StockPdfGenerator {
    fn generate_pdf(&self, items: &[StockReportResponse], group_by: StockGroupBy) -> Vec<u8> {
        let (columns, sections) = match group_by {
            StockGroupBy::Warehouse => (
                vec![
                    Column::new(messages::text("inventory.warehouses.reports.product"), 2.6, Align::Left),
                    Column::new(messages::text("inventory.warehouses.reports.sku"), 1.4, Align::Left),
                    Column::new(
                        messages::text("inventory.warehouses.reports.category"),
                        2.0,
                        Align::Left,
                    ),
                    Column::new(messages::text("inventory.warehouses.reports.stock"), 1.0, Align::Right),
                    Column::new(messages::text("inventory.warehouses.reports.price"), 1.2, Align::Right),
                    Column::new(
                        messages::text("inventory.warehouses.reports.totalValue"),
                        1.3,
                        Align::Right,
                    ),
                ],
                warehouse_sections(items),
            ),
            StockGroupBy::Product => (
                vec![
                    Column::new(
                        messages::text("inventory.warehouses.reports.warehouse"),
                        3.0,
                        Align::Left,
                    ),
                    Column::new(messages::text("inventory.warehouses.reports.stock"), 1.0, Align::Right),
                    Column::new(messages::text("inventory.warehouses.reports.price"), 1.2, Align::Right),
                    Column::new(
                        messages::text("inventory.warehouses.reports.totalValue"),
                        1.3,
                        Align::Right,
                    ),
                ],
                product_sections(items),
            ),
        };
        let subtitle = format!(
            "{}{}",
            messages::text("inventory.warehouses.reports.generatedOn"),
            messages::today_dd_mm_yyyy()
        );
        pdf::render_sectioned_table(
            &messages::text("inventory.warehouses.reports.warehouseStock"),
            Some(&subtitle),
            &columns,
            &sections,
            &[],
        )
    }
}
