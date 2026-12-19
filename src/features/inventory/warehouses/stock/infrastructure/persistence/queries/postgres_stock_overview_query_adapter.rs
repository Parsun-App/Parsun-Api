use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::dto::response::stock_overview_group::StockOverviewGroup;
use crate::features::inventory::warehouses::stock::application::dto::response::stock_overview_item::StockOverviewItem;
use crate::features::inventory::warehouses::stock::application::dto::response::stock_overview_response::{
    StockOverviewOption, StockOverviewResponse, StockOverviewSummary,
};
use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::ports::out::stock_overview_query_gateway::StockOverviewQueryGateway;
use crate::features::inventory::warehouses::stock::application::queries::model::stock_overview_filter::StockOverviewFilter;
use crate::features::inventory::warehouses::stock::application::queries::model::stock_overview_group_by::StockOverviewGroupBy;
use crate::shared::dto::PageResponse;

const FROM_STOCK: &str = r#"FROM warehouse_stock ws
JOIN warehouses w ON w.id = ws.warehouse_id
JOIN products p ON p.id = ws.product_id
LEFT JOIN categories c ON c.id = p.category_id"#;

const WHERE_BASE: &str = r#"WHERE ($1::uuid IS NULL OR ws.warehouse_id = $1)
AND ($2::uuid IS NULL OR p.category_id = $2)
AND ($3::text IS NULL OR p.name ILIKE '%' || $3 || '%' OR p.code ILIKE '%' || $3 || '%' OR w.name ILIKE '%' || $3 || '%')
AND ($4::uuid IS NULL OR ws.product_id = $4)
AND ($5::boolean IS NOT TRUE OR ws.quantity > 0)"#;

#[derive(Debug, db::FromRow)]
struct TotalsRow {
    row_count: i64,
    product_count: i64,
    warehouse_count: i64,
    total_quantity: f64,
    reserved_quantity: f64,
    available_quantity: f64,
}

#[derive(Debug, db::FromRow)]
struct OverviewItemRow {
    id: Uuid,
    warehouse_id: Uuid,
    warehouse_name: String,
    product_id: Uuid,
    product_code: String,
    product_name: String,
    category_id: Option<Uuid>,
    category_name: Option<String>,
    composite: bool,
    quantity: f64,
    reserved: f64,
    available: f64,
}

#[derive(Debug, db::FromRow)]
struct GroupRow {
    group_id: String,
    group_name: String,
    product_code: Option<String>,
    category_name: Option<String>,
    quantity: f64,
    reserved: f64,
    available: f64,
    product_count: i64,
    warehouse_count: i64,
}

#[derive(Debug, db::FromRow)]
struct OptionRow {
    id: Uuid,
    name: String,
}

#[derive(Clone, Default)]
pub struct PostgresStockOverviewQueryAdapter;

impl PostgresStockOverviewQueryAdapter {
    pub fn new() -> Self {
        Self
    }

    async fn totals(
        &self,
        warehouse_id: Option<Uuid>,
        category_id: Option<Uuid>,
        product_id: Option<Uuid>,
        in_stock_only: bool,
        search: Option<String>,
    ) -> Result<TotalsRow, StockError> {
        let sql = format!(
            r#"SELECT COUNT(*) AS row_count, COUNT(DISTINCT p.id) AS product_count,
            COUNT(DISTINCT w.id) AS warehouse_count,
            COALESCE(SUM(ws.quantity), 0)::float8 AS total_quantity,
            COALESCE(SUM(ws.reserved), 0)::float8 AS reserved_quantity,
            COALESCE(SUM(ws.quantity - ws.reserved), 0)::float8 AS available_quantity
            {FROM_STOCK} {WHERE_BASE}"#
        );
        let connection = db::default_connection()?;
        let row: Option<TotalsRow> = connection
            .query(AssertSqlSafe(sql))
            .bind(warehouse_id)
            .bind(category_id)
            .bind(search)
            .bind(product_id)
            .bind(in_stock_only)
            .select_one_as()
            .await?;
        row.ok_or_else(|| StockError::Infrastructure("Unable to compute stock summary".into()))
    }

    async fn fetch_items(
        &self,
        warehouse_id: Option<Uuid>,
        category_id: Option<Uuid>,
        product_id: Option<Uuid>,
        in_stock_only: bool,
        search: Option<String>,
        extra: Option<(&str, Uuid)>,
        limit: Option<(i64, i64)>,
    ) -> Result<Vec<StockOverviewItem>, StockError> {
        let has_extra = extra.is_some();
        let mut sql = format!(
            r#"SELECT ws.id, w.id AS warehouse_id, w.name AS warehouse_name,
            p.id AS product_id, p.code AS product_code, p.name AS product_name,
            c.id AS category_id, c.name AS category_name, p.composite,
            ws.quantity::float8 AS quantity, ws.reserved::float8 AS reserved,
            (ws.quantity - ws.reserved)::float8 AS available
            {FROM_STOCK} {WHERE_BASE}"#
        );
        if let Some((column, _)) = &extra {
            sql.push_str(&format!(" AND {column} = $6"));
        }
        sql.push_str(
            " ORDER BY CASE WHEN $3::text IS NOT NULL AND (p.name ILIKE $3 || '%' OR p.code ILIKE $3 || '%' OR w.name ILIKE $3 || '%') THEN 0 ELSE 1 END, w.name, p.name, p.code, ws.id",
        );
        if limit.is_some() {
            if has_extra {
                sql.push_str(" LIMIT $7 OFFSET $8");
            } else {
                sql.push_str(" LIMIT $6 OFFSET $7");
            }
        }
        let connection = db::default_connection()?;
        let mut query = connection
            .query(AssertSqlSafe(sql))
            .bind(warehouse_id)
            .bind(category_id)
            .bind(search)
            .bind(product_id)
            .bind(in_stock_only);
        if let Some((_, value)) = extra {
            query = query.bind(value);
        }
        if let Some((limit, offset)) = limit {
            query = query.bind(limit).bind(offset);
        }
        let rows: Vec<OverviewItemRow> = query.select_as().await?;
        Ok(rows
            .into_iter()
            .map(|row| StockOverviewItem {
                id: row.id,
                warehouse_id: row.warehouse_id,
                warehouse_name: row.warehouse_name,
                product_id: row.product_id,
                product_code: row.product_code,
                product_name: row.product_name,
                category_id: row.category_id,
                category_name: row.category_name,
                composite: row.composite,
                quantity: row.quantity,
                reserved: row.reserved,
                available: row.available,
            })
            .collect())
    }

    async fn fetch_options(&self, table: &str) -> Result<Vec<StockOverviewOption>, StockError> {
        let sql = format!("SELECT id, name FROM {table} ORDER BY name, id");
        let connection = db::default_connection()?;
        let rows: Vec<OptionRow> = connection.query(AssertSqlSafe(sql)).select_as().await?;
        Ok(rows
            .into_iter()
            .map(|row| StockOverviewOption {
                id: row.id,
                name: row.name,
            })
            .collect())
    }

    async fn fetch_groups(
        &self,
        filter: &StockOverviewFilter,
        search: Option<String>,
    ) -> Result<Vec<GroupRow>, StockError> {
        let by_product = filter.group_by == StockOverviewGroupBy::Product;
        let columns = if by_product {
            "p.id::text AS group_id, p.name AS group_name, p.code AS product_code, c.name AS category_name"
        } else {
            "w.id::text AS group_id, w.name AS group_name, NULL::text AS product_code, NULL::text AS category_name"
        };
        let group_columns = if by_product {
            "p.id, p.name, p.code, c.name"
        } else {
            "w.id, w.name"
        };
        let order = if by_product {
            "p.name, p.code, p.id"
        } else {
            "w.name, w.id"
        };
        let sql = format!(
            r#"SELECT {columns},
            SUM(ws.quantity)::float8 AS quantity, SUM(ws.reserved)::float8 AS reserved,
            SUM(ws.quantity - ws.reserved)::float8 AS available,
            COUNT(DISTINCT p.id) AS product_count, COUNT(DISTINCT w.id) AS warehouse_count
            {FROM_STOCK} {WHERE_BASE}
            GROUP BY {group_columns}
            ORDER BY CASE WHEN $3::text IS NOT NULL AND ({group_name_expr} ILIKE $3 || '%') THEN 0 ELSE 1 END, {order}
            LIMIT $6 OFFSET $7"#,
            group_name_expr = if by_product { "p.name" } else { "w.name" }
        );
        let connection = db::default_connection()?;
        let offset = filter.page * filter.size;
        let rows: Vec<GroupRow> = connection
            .query(AssertSqlSafe(sql))
            .bind(filter.warehouse_id)
            .bind(filter.category_id)
            .bind(search)
            .bind(filter.product_id)
            .bind(filter.in_stock_only)
            .bind(filter.size)
            .bind(offset)
            .select_as()
            .await?;
        Ok(rows)
    }
}

impl StockOverviewQueryGateway for PostgresStockOverviewQueryAdapter {
    async fn search(&self, filter: &StockOverviewFilter) -> Result<StockOverviewResponse, StockError> {
        let search = if filter.search.is_empty() {
            None
        } else {
            Some(filter.search.to_lowercase())
        };
        let totals = self
            .totals(
                filter.warehouse_id,
                filter.category_id,
                filter.product_id,
                filter.in_stock_only,
                search.clone(),
            )
            .await?;
        let summary = StockOverviewSummary {
            product_count: totals.product_count,
            warehouse_count: totals.warehouse_count,
            total_quantity: totals.total_quantity,
            reserved_quantity: totals.reserved_quantity,
            available_quantity: totals.available_quantity,
        };
        let warehouses = self.fetch_options("warehouses").await?;
        let categories = self.fetch_options("categories").await?;

        if filter.group_by == StockOverviewGroupBy::None {
            let items = self
                .fetch_items(
                    filter.warehouse_id,
                    filter.category_id,
                    filter.product_id,
                    filter.in_stock_only,
                    search,
                    None,
                    Some((filter.size, filter.page * filter.size)),
                )
                .await?;
            let stock = PageResponse::new(items, totals.row_count, filter.size, filter.page);
            return Ok(StockOverviewResponse {
                stock: Some(stock),
                summary,
                warehouses,
                categories,
                group_by: filter.group_by,
                groups: None,
            });
        }

        let by_product = filter.group_by == StockOverviewGroupBy::Product;
        let identity = if by_product { "p.id" } else { "w.id" };
        let group_rows = self.fetch_groups(filter, search.clone()).await?;
        let mut groups = Vec::with_capacity(group_rows.len());
        for row in group_rows {
            let group_id = Uuid::parse_str(&row.group_id)
                .map_err(|_| StockError::Infrastructure("Invalid stock group id".into()))?;
            let items = self
                .fetch_items(
                    filter.warehouse_id,
                    filter.category_id,
                    filter.product_id,
                    filter.in_stock_only,
                    search.clone(),
                    Some((identity, group_id)),
                    None,
                )
                .await?;
            groups.push(StockOverviewGroup {
                id: row.group_id,
                name: row.group_name,
                product_code: row.product_code,
                category_name: row.category_name,
                quantity: row.quantity,
                reserved: row.reserved,
                available: row.available,
                product_count: row.product_count,
                warehouse_count: row.warehouse_count,
                items,
            });
        }
        let group_count = if by_product {
            summary.product_count
        } else {
            summary.warehouse_count
        };
        Ok(StockOverviewResponse {
            stock: None,
            summary,
            warehouses,
            categories,
            group_by: filter.group_by,
            groups: Some(PageResponse::new(groups, group_count, filter.size, filter.page)),
        })
    }
}
