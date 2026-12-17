use laravel::db::{self, AssertSqlSafe};

use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::CatalogPdfQuery;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_report_query::CatalogReportQuery;
use crate::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::catalog_report_repository_port::CatalogReportRepositoryPort;
use crate::features::inventory::warehouses::reporting::infrastructure::persistence::projections::catalog_report_projection::CatalogReportProjection;
use crate::shared::dto::PageResponse;

const FROM_CATALOG: &str = r#"FROM warehouse_stock ws
JOIN products p ON p.id = ws.product_id
JOIN categories c ON c.id = p.category_id
JOIN warehouses w ON w.id = ws.warehouse_id"#;

const SELECT_COLUMNS: &str = r#"SELECT p.id AS product_id, p.name AS product_name, p.code AS sku,
c.id AS category_id, c.name AS category_name, p.composite, w.id AS warehouse_id,
w.name AS warehouse_name, ws.quantity::float8 AS quantity, p.base_unit AS base_unit, p.active"#;

const WHERE_CATALOG: &str = r#"WHERE ($1::text IS NULL OR p.name ILIKE '%' || $1 || '%')
AND ($2::uuid IS NULL OR p.category_id = $2)
AND ($3::uuid IS NULL OR ws.warehouse_id = $3)
AND ($4::boolean IS NULL OR p.composite = $4)
AND ($5::boolean IS NULL OR ($5 = TRUE AND ws.quantity > 0) OR ($5 = FALSE))"#;

const WHERE_EXCEL: &str = r#"WHERE ($1::text IS NULL OR p.name ILIKE '%' || $1 || '%')
AND ($2::uuid IS NULL OR p.category_id = $2)
AND ($3::uuid IS NULL OR ws.warehouse_id = $3)
AND ($4::boolean IS NULL OR p.composite = $4)
AND ($5::boolean IS NULL OR ($5 = TRUE AND ws.quantity > 0) OR ($5 = FALSE AND ws.quantity = 0))"#;

#[derive(Clone, Default)]
pub struct CatalogReportRepositoryAdapter;

impl CatalogReportRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

fn to_response(row: CatalogReportProjection) -> CatalogReportResponse {
    CatalogReportResponse {
        product_id: row.product_id,
        product_name: row.product_name,
        sku: row.sku,
        category_id: row.category_id,
        category_name: row.category_name,
        composite: row.composite,
        warehouse_id: row.warehouse_id,
        warehouse_name: row.warehouse_name,
        quantity: row.quantity,
        base_unit: row.base_unit,
        active: row.active,
    }
}

impl CatalogReportRepositoryPort for CatalogReportRepositoryAdapter {
    async fn find_catalog(&self, query: &CatalogReportQuery) -> Result<PageResponse<CatalogReportResponse>, ReportError> {
        let search = query.search.as_ref().map(|value| value.trim().to_owned()).filter(|value| !value.is_empty());
        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) {FROM_CATALOG} {WHERE_CATALOG}");
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(search.clone())
            .bind(query.category_id)
            .bind(query.warehouse_id)
            .bind(query.composite)
            .bind(query.with_stock)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let rows_sql = format!(
            "{SELECT_COLUMNS} {FROM_CATALOG} {WHERE_CATALOG} ORDER BY c.name ASC, p.name ASC, w.name ASC LIMIT $6 OFFSET $7"
        );
        let offset = query.page * query.size;
        let rows: Vec<CatalogReportProjection> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(search)
            .bind(query.category_id)
            .bind(query.warehouse_id)
            .bind(query.composite)
            .bind(query.with_stock)
            .bind(query.size)
            .bind(offset)
            .select_as()
            .await?;
        let content = rows.into_iter().map(to_response).collect();
        Ok(PageResponse::new(content, total, query.size, query.page))
    }

    async fn find_all_for_excel(&self, query: &CatalogPdfQuery) -> Result<Vec<CatalogReportResponse>, ReportError> {
        let search = query.search.as_ref().map(|value| value.trim().to_owned()).filter(|value| !value.is_empty());
        let connection = db::default_connection()?;
        let sql = format!(
            "{SELECT_COLUMNS} {FROM_CATALOG} {WHERE_EXCEL} ORDER BY c.name ASC, p.name ASC, w.name ASC"
        );
        let rows: Vec<CatalogReportProjection> = connection
            .query(AssertSqlSafe(sql))
            .bind(search)
            .bind(query.category_id)
            .bind(query.warehouse_id)
            .bind(query.composite)
            .bind(query.with_stock)
            .select_as()
            .await?;
        Ok(rows.into_iter().map(to_response).collect())
    }
}
