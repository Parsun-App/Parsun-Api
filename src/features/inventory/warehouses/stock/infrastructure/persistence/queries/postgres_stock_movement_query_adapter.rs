use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::movements::model::stock_movement_filter::StockMovementFilter;
use crate::features::inventory::warehouses::stock::application::movements::model::stock_movement_group_by::StockMovementGroupBy;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movement_group::StockMovementGroup;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movement_response::StockMovementResponse;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movements_response::{
    StockMovementsProductOption, StockMovementsResponse, StockMovementsSummary, StockMovementsWarehouseOption,
};
use crate::features::inventory::warehouses::stock::application::ports::out::stock_movement_query_gateway::StockMovementQueryGateway;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use crate::features::inventory::warehouses::stock::domain::valueobjects::reference_type::ReferenceType;
use crate::shared::dto::PageResponse;

const FROM_MOVEMENTS: &str = r#"FROM stock_movements sm
JOIN warehouses w ON w.id = sm.warehouse_id
JOIN products p ON p.id = sm.product_id
LEFT JOIN categories c ON c.id = p.category_id"#;

const ENTRY_QUANTITY: &str = r#"COALESCE(SUM(CASE WHEN sm.movement_type IN ('ENTRY', 'TRANSFER_IN', 'RETURN_ENTRY', 'CANCEL_ENTRY') OR (sm.movement_type = 'ADJUSTMENT' AND sm.new_stock > sm.previous_stock) THEN sm.quantity ELSE 0 END), 0)::float8 AS entry_quantity"#;

const EXIT_QUANTITY: &str = r#"COALESCE(SUM(CASE WHEN sm.movement_type IN ('EXIT', 'TRANSFER_OUT', 'COMPONENT_EXIT', 'SALE_EXIT', 'PURCHASE_RETURN_EXIT') OR (sm.movement_type = 'ADJUSTMENT' AND sm.new_stock < sm.previous_stock) THEN sm.quantity ELSE 0 END), 0)::float8 AS exit_quantity"#;

const WHERE_BASE: &str = r#"WHERE ($1::text IS NULL OR sm.warehouse_id = ANY(string_to_array($1::text, ',')::uuid[]))
AND ($2::text IS NULL OR sm.product_id = ANY(string_to_array($2::text, ',')::uuid[]))
AND ($3::text IS NULL OR sm.movement_type = ANY(string_to_array($3::text, ',')::text[]))
AND ($4::text IS NULL OR p.category_id = ANY(string_to_array($4::text, ',')::uuid[]))
AND ($5::text IS NULL OR p.name ILIKE '%' || $5 || '%' OR p.code ILIKE '%' || $5 || '%' OR w.name ILIKE '%' || $5 || '%' OR COALESCE(sm.reference_number, '') ILIKE '%' || $5 || '%')"#;

enum BindVal {
    Uuid(Uuid),
    Text(String),
}

struct GroupSpec {
    select: &'static str,
    group_by: &'static str,
    order: &'static str,
    identity: &'static str,
    uuid_identity: bool,
}

#[derive(Debug, db::FromRow)]
struct TotalsRow {
    movement_count: i64,
    product_count: i64,
    warehouse_count: i64,
    movement_type_count: i64,
    entry_quantity: f64,
    exit_quantity: f64,
}

#[derive(Debug, db::FromRow)]
struct MovementRow {
    id: Uuid,
    warehouse_id: Uuid,
    warehouse_name: String,
    product_id: Uuid,
    product_code: String,
    product_name: String,
    category_name: Option<String>,
    movement_type: String,
    quantity: f64,
    previous_stock: f64,
    new_stock: f64,
    origin_movement_id: Option<Uuid>,
    transfer_batch_id: Option<String>,
    reference_type: Option<String>,
    reference_id: Option<Uuid>,
    reference_number: Option<String>,
    notes: Option<String>,
    created_at: String,
}

#[derive(Debug, db::FromRow)]
struct GroupRow {
    group_id: String,
    group_name: String,
    product_code: Option<String>,
    category_name: Option<String>,
    warehouse_name: Option<String>,
    movement_type: Option<String>,
    movement_count: i64,
    entry_quantity: f64,
    exit_quantity: f64,
}

#[derive(Debug, db::FromRow)]
struct IdNameRow {
    id: Uuid,
    name: String,
}

#[derive(Debug, db::FromRow)]
struct ProductOptionRow {
    id: Uuid,
    name: String,
    code: String,
}

fn join_uuids(ids: &[Uuid]) -> Option<String> {
    (!ids.is_empty()).then(|| ids.iter().map(Uuid::to_string).collect::<Vec<_>>().join(","))
}

fn join_movement_types(types: &[MovementType]) -> Option<String> {
    (!types.is_empty()).then(|| types.iter().map(MovementType::as_str).collect::<Vec<_>>().join(","))
}

#[derive(Clone, Default)]
pub struct PostgresStockMovementQueryAdapter;

impl PostgresStockMovementQueryAdapter {
    pub fn new() -> Self {
        Self
    }

    async fn totals(
        &self,
        warehouse_ids: Option<String>,
        product_ids: Option<String>,
        movement_types: Option<String>,
        category_ids: Option<String>,
        search: Option<String>,
    ) -> Result<TotalsRow, StockError> {
        let sql = format!(
            r#"SELECT COUNT(*) AS movement_count,
            COUNT(DISTINCT sm.product_id) AS product_count,
            COUNT(DISTINCT sm.warehouse_id) AS warehouse_count,
            COUNT(DISTINCT sm.movement_type) AS movement_type_count,
            {ENTRY_QUANTITY}, {EXIT_QUANTITY}
            {FROM_MOVEMENTS} {WHERE_BASE}"#
        );
        let connection = db::default_connection()?;
        let row: Option<TotalsRow> = connection
            .query(AssertSqlSafe(sql))
            .bind(warehouse_ids)
            .bind(product_ids)
            .bind(movement_types)
            .bind(category_ids)
            .bind(search)
            .select_one_as()
            .await?;
        row.ok_or_else(|| StockError::Infrastructure("Unable to compute movement summary".into()))
    }

    #[allow(clippy::too_many_arguments)]
    async fn fetch_items(
        &self,
        warehouse_ids: Option<String>,
        product_ids: Option<String>,
        movement_types: Option<String>,
        category_ids: Option<String>,
        search: Option<String>,
        extra: Option<(&str, BindVal)>,
        limit: Option<(i64, i64)>,
    ) -> Result<Vec<StockMovementResponse>, StockError> {
        let has_extra = extra.is_some();
        let mut sql = format!(
            r#"SELECT sm.id, sm.warehouse_id, w.name AS warehouse_name, sm.product_id,
            p.code AS product_code, p.name AS product_name, c.name AS category_name,
            sm.movement_type, sm.quantity::float8 AS quantity,
            sm.previous_stock::float8 AS previous_stock, sm.new_stock::float8 AS new_stock,
            sm.origin_movement_id, sm.transfer_batch_id, sm.reference_type,
            sm.reference_id, sm.reference_number, sm.notes,
            to_char(sm.created_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS created_at
            {FROM_MOVEMENTS} {WHERE_BASE}"#
        );
        if let Some((column, _)) = &extra {
            sql.push_str(&format!(" AND {column} = $6"));
        }
        sql.push_str(
            " ORDER BY CASE WHEN $5::text IS NOT NULL AND (p.name ILIKE $5 || '%' OR p.code ILIKE $5 || '%' OR w.name ILIKE $5 || '%' OR COALESCE(sm.reference_number, '') ILIKE $5 || '%') THEN 0 ELSE 1 END, sm.created_at DESC, sm.id DESC",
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
            .bind(warehouse_ids)
            .bind(product_ids)
            .bind(movement_types)
            .bind(category_ids)
            .bind(search);
        if let Some((_, value)) = extra {
            query = match value {
                BindVal::Uuid(id) => query.bind(id),
                BindVal::Text(text) => query.bind(text),
            };
        }
        if let Some((limit, offset)) = limit {
            query = query.bind(limit).bind(offset);
        }
        let rows: Vec<MovementRow> = query.select_as().await?;
        let mut items = Vec::with_capacity(rows.len());
        for row in rows {
            let movement_type = MovementType::parse(&row.movement_type)
                .ok_or_else(|| StockError::Infrastructure("Invalid movement type".into()))?;
            let reference_type = row.reference_type.as_deref().and_then(ReferenceType::parse);
            items.push(StockMovementResponse {
                id: row.id,
                warehouse_id: row.warehouse_id,
                warehouse_name: Some(row.warehouse_name),
                product_id: row.product_id,
                product_code: row.product_code,
                product_name: row.product_name,
                category_name: row.category_name,
                movement_type,
                quantity: row.quantity,
                previous_stock: row.previous_stock,
                new_stock: row.new_stock,
                origin_movement_id: row.origin_movement_id,
                transfer_batch_id: row.transfer_batch_id,
                reference_type,
                reference_id: row.reference_id,
                reference_number: row.reference_number,
                notes: row.notes,
                created_at: row.created_at,
            });
        }
        Ok(items)
    }

    async fn fetch_warehouses(&self) -> Result<Vec<StockMovementsWarehouseOption>, StockError> {
        let sql = "SELECT id, name FROM warehouses ORDER BY name, id";
        let connection = db::default_connection()?;
        let rows: Vec<IdNameRow> = connection.query(AssertSqlSafe(sql.to_owned())).select_as().await?;
        Ok(rows
            .into_iter()
            .map(|row| StockMovementsWarehouseOption {
                id: row.id,
                name: row.name,
            })
            .collect())
    }

    async fn fetch_products(&self) -> Result<Vec<StockMovementsProductOption>, StockError> {
        let sql = "SELECT id, name, code FROM products ORDER BY name, code, id";
        let connection = db::default_connection()?;
        let rows: Vec<ProductOptionRow> = connection.query(AssertSqlSafe(sql.to_owned())).select_as().await?;
        Ok(rows
            .into_iter()
            .map(|row| StockMovementsProductOption {
                id: row.id,
                name: row.name,
                code: row.code,
            })
            .collect())
    }

    fn group_spec(group_by: StockMovementGroupBy) -> Result<GroupSpec, StockError> {
        match group_by {
            StockMovementGroupBy::Product => Ok(GroupSpec {
                select: "p.id::text AS group_id, p.name AS group_name, p.code AS product_code, c.name AS category_name, NULL::text AS warehouse_name, NULL::text AS movement_type",
                group_by: "p.id, p.name, p.code, c.name",
                order: "p.name, p.code, p.id",
                identity: "p.id",
                uuid_identity: true,
            }),
            StockMovementGroupBy::Warehouse => Ok(GroupSpec {
                select: "w.id::text AS group_id, w.name AS group_name, NULL::text AS product_code, NULL::text AS category_name, w.name AS warehouse_name, NULL::text AS movement_type",
                group_by: "w.id, w.name",
                order: "w.name, w.id",
                identity: "w.id",
                uuid_identity: true,
            }),
            StockMovementGroupBy::MovementType => Ok(GroupSpec {
                select: "sm.movement_type AS group_id, sm.movement_type AS group_name, NULL::text AS product_code, NULL::text AS category_name, NULL::text AS warehouse_name, sm.movement_type AS movement_type",
                group_by: "sm.movement_type",
                order: "sm.movement_type",
                identity: "sm.movement_type",
                uuid_identity: false,
            }),
            StockMovementGroupBy::None => Err(StockError::Validation("Cannot group movements by NONE".into())),
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn fetch_groups(
        &self,
        filter: &StockMovementFilter,
        warehouse_ids: Option<String>,
        product_ids: Option<String>,
        movement_types: Option<String>,
        category_ids: Option<String>,
        search: Option<String>,
        spec: &GroupSpec,
    ) -> Result<Vec<GroupRow>, StockError> {
        let search_prefix = match spec.identity {
            "p.id" => "p.name ILIKE $5 || '%' OR p.code ILIKE $5 || '%'",
            "w.id" => "w.name ILIKE $5 || '%'",
            _ => "sm.movement_type ILIKE $5 || '%'",
        };
        let sql = format!(
            r#"SELECT {}, COUNT(*) AS movement_count, {}, {}
            {FROM_MOVEMENTS} {WHERE_BASE}
            GROUP BY {}
            ORDER BY CASE WHEN $5::text IS NOT NULL AND ({search_prefix}) THEN 0 ELSE 1 END,
                {} LIMIT $6 OFFSET $7"#,
            spec.select, ENTRY_QUANTITY, EXIT_QUANTITY, spec.group_by, spec.order
        );
        let connection = db::default_connection()?;
        let offset = filter.page * filter.size;
        let rows: Vec<GroupRow> = connection
            .query(AssertSqlSafe(sql))
            .bind(warehouse_ids)
            .bind(product_ids)
            .bind(movement_types)
            .bind(category_ids)
            .bind(search)
            .bind(filter.size)
            .bind(offset)
            .select_as()
            .await?;
        Ok(rows)
    }
}

impl StockMovementQueryGateway for PostgresStockMovementQueryAdapter {
    async fn search(&self, filter: &StockMovementFilter) -> Result<StockMovementsResponse, StockError> {
        let search = if filter.search.is_empty() {
            None
        } else {
            Some(filter.search.to_lowercase())
        };
        let warehouse_ids = join_uuids(&filter.warehouse_ids);
        let product_ids = join_uuids(&filter.product_ids);
        let movement_types = join_movement_types(&filter.movement_types);
        let category_ids = join_uuids(&filter.category_ids);
        let totals = self
            .totals(
                warehouse_ids.clone(),
                product_ids.clone(),
                movement_types.clone(),
                category_ids.clone(),
                search.clone(),
            )
            .await?;
        let summary = StockMovementsSummary {
            movement_count: totals.movement_count,
            product_count: totals.product_count,
            warehouse_count: totals.warehouse_count,
            entry_quantity: totals.entry_quantity,
            exit_quantity: totals.exit_quantity,
            net_quantity: totals.entry_quantity - totals.exit_quantity,
        };
        let warehouses = self.fetch_warehouses().await?;
        let products = self.fetch_products().await?;

        if filter.group_by == StockMovementGroupBy::None {
            let items = self
                .fetch_items(
                    warehouse_ids,
                    product_ids,
                    movement_types,
                    category_ids,
                    search,
                    None,
                    Some((filter.size, filter.page * filter.size)),
                )
                .await?;
            let movements = PageResponse::new(items, summary.movement_count, filter.size, filter.page);
            return Ok(StockMovementsResponse::ungrouped(
                summary, warehouses, products, movements,
            ));
        }

        let spec = Self::group_spec(filter.group_by)?;
        let group_rows = self
            .fetch_groups(
                filter,
                warehouse_ids.clone(),
                product_ids.clone(),
                movement_types.clone(),
                category_ids.clone(),
                search.clone(),
                &spec,
            )
            .await?;
        let group_count = match filter.group_by {
            StockMovementGroupBy::Product => summary.product_count,
            StockMovementGroupBy::Warehouse => summary.warehouse_count,
            StockMovementGroupBy::MovementType => totals.movement_type_count,
            StockMovementGroupBy::None => summary.movement_count,
        };
        let mut groups = Vec::with_capacity(group_rows.len());
        for row in group_rows {
            let extra_value = if spec.uuid_identity {
                let id = Uuid::parse_str(&row.group_id)
                    .map_err(|_| StockError::Infrastructure("Invalid movement group id".into()))?;
                BindVal::Uuid(id)
            } else {
                BindVal::Text(row.group_id.clone())
            };
            let items = self
                .fetch_items(
                    warehouse_ids.clone(),
                    product_ids.clone(),
                    movement_types.clone(),
                    category_ids.clone(),
                    search.clone(),
                    Some((spec.identity, extra_value)),
                    None,
                )
                .await?;
            let movement_type_value = row.movement_type.as_deref().and_then(MovementType::parse);
            groups.push(StockMovementGroup {
                id: row.group_id,
                name: row.group_name,
                movement_type: movement_type_value,
                product_code: row.product_code,
                category_name: row.category_name,
                warehouse_name: row.warehouse_name,
                movement_count: row.movement_count,
                entry_quantity: row.entry_quantity,
                exit_quantity: row.exit_quantity,
                net_quantity: row.entry_quantity - row.exit_quantity,
                items,
            });
        }
        Ok(StockMovementsResponse::grouped(
            summary,
            warehouses,
            products,
            filter.group_by,
            PageResponse::new(groups, group_count, filter.size, filter.page),
        ))
    }
}
