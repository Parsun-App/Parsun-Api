use laravel::db::{self, AssertSqlSafe};

use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::movements_pdf_query::MovementsPdfQuery;
use crate::features::inventory::warehouses::reporting::application::dto::response::movement_report_response::MovementReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::movements_report_repository_port::MovementsReportRepositoryPort;
use crate::features::inventory::warehouses::reporting::infrastructure::persistence::projections::movements_report_projection::MovementsReportProjection;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;

fn join_uuids(ids: &[uuid::Uuid]) -> Option<String> {
    (!ids.is_empty()).then(|| ids.iter().map(uuid::Uuid::to_string).collect::<Vec<_>>().join(","))
}

fn join_movement_types(types: &[MovementType]) -> Option<String> {
    (!types.is_empty()).then(|| types.iter().map(MovementType::as_str).collect::<Vec<_>>().join(","))
}

#[derive(Clone, Default)]
pub struct MovementsReportRepositoryAdapter;

impl MovementsReportRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl MovementsReportRepositoryPort for MovementsReportRepositoryAdapter {
    async fn find_all_for_pdf(&self, query: &MovementsPdfQuery) -> Result<Vec<MovementReportResponse>, ReportError> {
        let sql = r#"SELECT sm.id AS movement_id, w.name AS warehouse_name, p.name AS product_name,
            p.code AS sku, sm.movement_type, sm.quantity::float8 AS quantity,
            sm.previous_stock::float8 AS previous_stock, sm.new_stock::float8 AS new_stock,
            p.base_unit AS base_unit, sm.notes,
            to_char(sm.created_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS created_at
            FROM stock_movements sm
            JOIN warehouses w ON w.id = sm.warehouse_id
            JOIN products p ON p.id = sm.product_id
            WHERE ($1::text IS NULL OR sm.warehouse_id = ANY(string_to_array($1::text, ',')::uuid[]))
              AND ($2::uuid IS NULL OR sm.product_id = $2)
              AND ($3::text IS NULL OR p.category_id = ANY(string_to_array($3::text, ',')::uuid[]))
              AND ($4::text IS NULL OR sm.movement_type = ANY(string_to_array($4::text, ',')))
              AND ($5::text IS NULL OR sm.created_at >= ($5::text)::date)
              AND ($6::text IS NULL OR sm.created_at < (($6::text)::date + INTERVAL '1 day'))
            ORDER BY sm.created_at DESC"#;
        let connection = db::default_connection()?;
        let rows: Vec<MovementsReportProjection> = connection
            .query(AssertSqlSafe(sql.to_owned()))
            .bind(join_uuids(&query.warehouse_ids))
            .bind(query.product_id)
            .bind(join_uuids(&query.category_ids))
            .bind(join_movement_types(&query.movement_types))
            .bind(query.date_from.clone())
            .bind(query.date_to.clone())
            .select_as()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| MovementReportResponse {
                movement_id: row.movement_id,
                warehouse_name: row.warehouse_name,
                product_name: row.product_name,
                sku: row.sku,
                movement_type: row.movement_type,
                quantity: row.quantity,
                previous_stock: row.previous_stock,
                new_stock: row.new_stock,
                base_unit: row.base_unit,
                notes: row.notes,
                created_at: row.created_at,
            })
            .collect())
    }
}
