use laravel::db::{self, AssertSqlSafe};

use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::StockPdfQuery;
use crate::features::inventory::warehouses::reporting::application::dto::response::stock_report_response::StockReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::stock_report_repository_port::StockReportRepositoryPort;
use crate::features::inventory::warehouses::reporting::infrastructure::persistence::projections::stock_report_projection::StockReportProjection;

#[derive(Clone, Default)]
pub struct StockReportRepositoryAdapter;

impl StockReportRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

fn join_ids(ids: &[uuid::Uuid]) -> Option<String> {
    (!ids.is_empty()).then(|| ids.iter().map(uuid::Uuid::to_string).collect::<Vec<_>>().join(","))
}

impl StockReportRepositoryPort for StockReportRepositoryAdapter {
    async fn find_all_for_pdf(&self, query: &StockPdfQuery) -> Result<Vec<StockReportResponse>, ReportError> {
        let sql = r#"SELECT w.name AS warehouse_name, p.name AS product_name, p.code AS sku,
            c.name AS category_name, ws.quantity::float8 AS quantity, p.base_unit AS base_unit,
            COALESCE(p.purchase_price, 0)::float8 AS purchase_price
            FROM warehouse_stock ws
            JOIN products p ON p.id = ws.product_id
            JOIN categories c ON c.id = p.category_id
            JOIN warehouses w ON w.id = ws.warehouse_id
            WHERE ($1::text IS NULL OR ws.warehouse_id = ANY(string_to_array($1::text, ',')::uuid[]))
              AND ($2::text IS NULL OR p.category_id = ANY(string_to_array($2::text, ',')::uuid[]))
              AND ($3::boolean IS NULL OR ($3 = TRUE AND ws.quantity > 0) OR ($3 = FALSE AND ws.quantity = 0))
              AND ($4::boolean IS NULL OR $4 = FALSE OR ((ws.minimum_stock > 0 AND ws.quantity <= ws.minimum_stock)
                   OR (ws.minimum_stock = 0 AND ws.quantity <= 5)))
            ORDER BY w.name, p.name"#;
        let connection = db::default_connection()?;
        let rows: Vec<StockReportProjection> = connection
            .query(AssertSqlSafe(sql.to_owned()))
            .bind(join_ids(&query.warehouse_ids))
            .bind(join_ids(&query.category_ids))
            .bind(query.with_stock)
            .bind(query.low_stock)
            .select_as()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| StockReportResponse {
                warehouse_name: row.warehouse_name,
                product_name: row.product_name,
                sku: row.sku,
                category_name: row.category_name,
                quantity: row.quantity,
                purchase_price: row.purchase_price,
                base_unit: row.base_unit,
                status: if row.quantity == 0.0 {
                    "OUT_OF_STOCK".to_owned()
                } else {
                    "IN_STOCK".to_owned()
                },
            })
            .collect())
    }
}
