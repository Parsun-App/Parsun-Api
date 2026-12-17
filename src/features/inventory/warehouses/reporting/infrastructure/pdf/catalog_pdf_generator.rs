use std::collections::HashMap;

use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::CatalogGroupBy;
use crate::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::catalog_pdf_port::CatalogPdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, TableSection};

#[derive(Clone, Default)]
pub struct CatalogPdfGenerator;
impl CatalogPdfGenerator { pub fn new() -> Self { Self } }

fn product_title(item: &CatalogReportResponse) -> String {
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

fn warehouse_name(item: &CatalogReportResponse) -> String {
    if item.warehouse_name.trim().is_empty() {
        messages::text("inventory.warehouses.reports.withoutWarehouse").to_owned()
    } else {
        item.warehouse_name.clone()
    }
}

fn product_sections(items: &[CatalogReportResponse]) -> Vec<TableSection> {
    let mut order: Vec<uuid::Uuid> = Vec::new();
    let mut by_product: HashMap<uuid::Uuid, Vec<&CatalogReportResponse>> = HashMap::new();
    for item in items {
        if !by_product.contains_key(&item.product_id) {
            order.push(item.product_id);
        }
        by_product.entry(item.product_id).or_default().push(item);
    }
    let mut grouped: Vec<Vec<&CatalogReportResponse>> = order
        .into_iter()
        .filter_map(|product_id| by_product.remove(&product_id))
        .collect();
    grouped.sort_by_cached_key(|warehouses| {
        let first = warehouses[0];
        (
            first.category_name.to_lowercase(),
            first.product_name.to_lowercase(),
            first.sku.to_lowercase(),
        )
    });
    grouped
        .into_iter()
        .map(|mut warehouses| {
            warehouses.sort_by_cached_key(|item| item.warehouse_name.to_lowercase());
            let first = warehouses[0];
            let total: f64 = warehouses.iter().map(|item| item.quantity).sum();
            let rows = warehouses
                .iter()
                .map(|item| {
                    vec![
                        warehouse_name(item),
                        messages::decimal_es(item.quantity, 2),
                    ]
                })
                .collect();
            let total_row = vec![
                messages::text("inventory.warehouses.reports.total").to_owned(),
                messages::decimal_es(total, 2),
            ];
            TableSection {
                title: product_title(first),
                rows,
                total: Some(total_row),
            }
        })
        .collect()
}

fn warehouse_sections(items: &[CatalogReportResponse]) -> Vec<TableSection> {
    let mut groups: HashMap<String, Vec<&CatalogReportResponse>> = HashMap::new();
    for item in items {
        groups.entry(warehouse_name(item)).or_default().push(item);
    }
    let mut sections: Vec<(String, Vec<&CatalogReportResponse>)> = groups.into_iter().collect();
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
            let rows = rows
                .into_iter()
                .map(|item| {
                    vec![
                        item.product_name.clone(),
                        item.sku.clone(),
                        item.category_name.clone(),
                        messages::decimal_es(item.quantity, 2),
                    ]
                })
                .collect();
            TableSection {
                title,
                rows,
                total: None,
            }
        })
        .collect()
}

impl CatalogPdfPort for CatalogPdfGenerator {
    fn generate_pdf(&self, items: &[CatalogReportResponse], group_by: CatalogGroupBy) -> Vec<u8> {
        let (columns, sections) = match group_by {
            CatalogGroupBy::Warehouse => (
                vec![
                    Column::new(messages::text("inventory.warehouses.reports.product"), 3.0, Align::Left),
                    Column::new(messages::text("inventory.warehouses.reports.sku"), 1.5, Align::Left),
                    Column::new(messages::text("inventory.warehouses.reports.category"), 2.0, Align::Left),
                    Column::new(messages::text("inventory.warehouses.reports.stock"), 1.2, Align::Right),
                ],
                warehouse_sections(items),
            ),
            CatalogGroupBy::Product => (
                vec![
                    Column::new(messages::text("inventory.warehouses.reports.warehouse"), 3.0, Align::Left),
                    Column::new(messages::text("inventory.warehouses.reports.stock"), 1.0, Align::Right),
                ],
                product_sections(items),
            ),
        };
        let subtitle = format!("{}{}", messages::text("inventory.warehouses.reports.generatedOn"), messages::today_dd_mm_yyyy());
        pdf::render_sectioned_table(
            &messages::text("inventory.warehouses.reports.productsReport"),
            Some(&subtitle),
            &columns,
            &sections,
            &[],
        )
    }
}
