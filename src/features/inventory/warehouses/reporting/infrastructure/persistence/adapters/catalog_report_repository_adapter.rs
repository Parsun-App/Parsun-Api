use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::CatalogPdfQuery;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_report_query::CatalogReportQuery;
use crate::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::catalog_report_repository_port::CatalogReportRepositoryPort;
use crate::features::inventory::warehouses::reporting::infrastructure::persistence::projections::catalog_report_projection::CatalogReportProjection;
use crate::shared::dto::PageResponse;

const SELECT_COLUMNS: &str = "SELECT p.id AS product_id, p.name AS product_name, p.code AS sku,
    c.id AS category_id, c.name AS category_name, p.composite,
    COALESCE(w.id, '00000000-0000-0000-0000-000000000000'::uuid) AS warehouse_id,
    COALESCE(w.name, '') AS warehouse_name,
    COALESCE(ws.quantity, 0)::float8 AS quantity,
    p.base_unit AS base_unit, p.active AS active";

struct ReportFilter<'a> {
    search: Option<&'a str>,
    category_ids: &'a [Uuid],
    warehouse_ids: &'a [Uuid],
    composite: Option<bool>,
    with_stock: Option<bool>,
    low_stock: Option<bool>,
}

enum Bind {
    Text(String),
    Uuid(Uuid),
    Bool(bool),
    I64(i64),
}

fn push_in_clause(
    sql: &mut String,
    prefix: &str,
    ids: &[Uuid],
    binds: &mut Vec<Bind>,
    next_placeholder: &mut usize,
) {
    sql.push_str(prefix);
    for (index, id) in ids.iter().enumerate() {
        if index > 0 {
            sql.push_str(", ");
        }
        sql.push_str(&format!("${}", *next_placeholder));
        *next_placeholder += 1;
        binds.push(Bind::Uuid(*id));
    }
    sql.push(')');
}

fn build_sql(
    select: &str,
    filter: &ReportFilter<'_>,
    include_order: bool,
    paginate: Option<(i64, i64)>,
) -> (String, Vec<Bind>) {
    let mut sql = String::from(select);
    sql.push_str(" FROM products p JOIN categories c ON c.id = p.category_id");
    let mut binds = Vec::new();
    let mut next = 1usize;

    match filter.with_stock {
        Some(false) => {
            sql.push_str(" LEFT JOIN warehouse_stock ws ON ws.product_id = p.id AND ws.quantity <= 0");
            if !filter.warehouse_ids.is_empty() {
                push_in_clause(
                    &mut sql,
                    " AND ws.warehouse_id IN (",
                    filter.warehouse_ids,
                    &mut binds,
                    &mut next,
                );
            }
            sql.push_str(" LEFT JOIN warehouses w ON w.id = ws.warehouse_id");
        }
        Some(true) => {
            sql.push_str(" JOIN warehouse_stock ws ON ws.product_id = p.id AND ws.quantity > 0");
            sql.push_str(" JOIN warehouses w ON w.id = ws.warehouse_id");
        }
        None => {
            sql.push_str(" JOIN warehouse_stock ws ON ws.product_id = p.id");
            sql.push_str(" JOIN warehouses w ON w.id = ws.warehouse_id");
        }
    }

    sql.push_str(" WHERE 1 = 1");
    if let Some(search) = filter.search {
        sql.push_str(&format!(
            " AND p.name ILIKE '%' || ${next} || '%'"
        ));
        next += 1;
        binds.push(Bind::Text(search.to_owned()));
    }
    if !filter.category_ids.is_empty() {
        push_in_clause(
            &mut sql,
            " AND p.category_id IN (",
            filter.category_ids,
            &mut binds,
            &mut next,
        );
    }
    if let Some(composite) = filter.composite {
        sql.push_str(&format!(" AND p.composite = ${next}"));
        next += 1;
        binds.push(Bind::Bool(composite));
    }
    if filter.with_stock != Some(false) && !filter.warehouse_ids.is_empty() {
        push_in_clause(
            &mut sql,
            " AND ws.warehouse_id IN (",
            filter.warehouse_ids,
            &mut binds,
            &mut next,
        );
    }
    if filter.with_stock == Some(false) {
        sql.push_str(
            " AND NOT EXISTS (SELECT 1 FROM warehouse_stock positive
                              WHERE positive.product_id = p.id AND positive.quantity > 0",
        );
        if !filter.warehouse_ids.is_empty() {
            push_in_clause(
                &mut sql,
                " AND positive.warehouse_id IN (",
                filter.warehouse_ids,
                &mut binds,
                &mut next,
            );
        }
        sql.push(')');
    }
    if filter.low_stock == Some(true) {
        if filter.with_stock == Some(false) {
            sql.push_str(" AND FALSE");
        } else {
            sql.push_str(
                " AND ws.quantity > 0
                  AND ((ws.minimum_stock > 0 AND ws.quantity <= ws.minimum_stock)
                       OR (ws.minimum_stock = 0 AND ws.quantity <= 5))",
            );
        }
    }
    if include_order {
        sql.push_str(" ORDER BY c.name ASC, p.name ASC, w.name ASC NULLS LAST, p.id ASC");
    }
    if let Some((limit, offset)) = paginate {
        sql.push_str(&format!(" LIMIT ${next}"));
        next += 1;
        binds.push(Bind::I64(limit));
        sql.push_str(&format!(" OFFSET ${next}"));
        binds.push(Bind::I64(offset));
    }
    (sql, binds)
}

macro_rules! apply_binds {
    ($query:expr, $binds:expr) => {{
        let mut query = $query;
        for bind in $binds {
            query = match bind {
                Bind::Text(value) => query.bind(value),
                Bind::Uuid(value) => query.bind(value),
                Bind::Bool(value) => query.bind(value),
                Bind::I64(value) => query.bind(value),
            };
        }
        query
    }};
}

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
        let search = query
            .search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let filter = ReportFilter {
            search: search.as_deref(),
            category_ids: &query.category_ids,
            warehouse_ids: &query.warehouse_ids,
            composite: query.composite,
            with_stock: query.with_stock,
            low_stock: query.low_stock,
        };
        let connection = db::default_connection()?;
        let (count_sql, count_binds) = build_sql("SELECT COUNT(*)", &filter, false, None);
        let count_query = apply_binds!(connection.query(AssertSqlSafe(count_sql)), count_binds);
        let total: i64 = count_query.scalar::<i64>().await?.unwrap_or(0);
        let (rows_sql, rows_binds) = build_sql(SELECT_COLUMNS, &filter, true, Some((query.size, query.page * query.size)));
        let rows_query = apply_binds!(connection.query(AssertSqlSafe(rows_sql)), rows_binds);
        let rows: Vec<CatalogReportProjection> = rows_query.select_as().await?;
        let content = rows.into_iter().map(to_response).collect();
        Ok(PageResponse::new(content, total, query.size, query.page))
    }

    async fn find_all_for_excel(&self, query: &CatalogPdfQuery) -> Result<Vec<CatalogReportResponse>, ReportError> {
        let search = query
            .search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let filter = ReportFilter {
            search: search.as_deref(),
            category_ids: &query.category_ids,
            warehouse_ids: &query.warehouse_ids,
            composite: query.composite,
            with_stock: query.with_stock,
            low_stock: query.low_stock,
        };
        let connection = db::default_connection()?;
        let (sql, binds) = build_sql(SELECT_COLUMNS, &filter, false, None);
        let query_builder = apply_binds!(connection.query(AssertSqlSafe(sql)), binds);
        let rows: Vec<CatalogReportProjection> = query_builder.select_as().await?;
        Ok(rows.into_iter().map(to_response).collect())
    }
}
