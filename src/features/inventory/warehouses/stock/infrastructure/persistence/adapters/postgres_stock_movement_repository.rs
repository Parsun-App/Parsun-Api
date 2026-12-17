use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::domain::entity::stock_movement::StockMovement;
use crate::features::inventory::warehouses::stock::domain::repository::stock_movement_repository::StockMovementRepository;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use crate::features::inventory::warehouses::stock::infrastructure::persistence::entities::stock_movement_entity::StockMovementEntity;

#[derive(Clone, Default)]
pub struct PostgresStockMovementRepository;

impl PostgresStockMovementRepository {
    pub fn new() -> Self {
        Self
    }
}

impl StockMovementRepository for PostgresStockMovementRepository {
    async fn save(&self, movement: &StockMovement) -> Result<StockMovement, StockError> {
        let id = movement.id();
        let warehouse_id = movement.warehouse_id();
        let product_id = movement.product_id();
        let movement_type = movement.movement_type().as_str();
        let quantity = movement.quantity();
        let previous_stock = movement.previous_stock();
        let new_stock = movement.new_stock();
        let origin_movement_id = movement.origin_movement_id();
        let transfer_batch_id = movement.transfer_batch_id();
        let reference_type = movement.reference_type().map(|value| value.as_str());
        let reference_id = movement.reference_id();
        let reference_number = movement.reference_number();
        let notes = movement.notes();

        let row: Option<StockMovementEntity> = db::query!(
            "INSERT INTO stock_movements (
                id, warehouse_id, product_id, movement_type, quantity, previous_stock,
                new_stock, origin_movement_id, transfer_batch_id, reference_type,
                reference_id, reference_number, notes, created_at
             ) VALUES (
                {id}, {warehouse_id}, {product_id}, {movement_type}, {quantity}, {previous_stock},
                {new_stock}, {origin_movement_id}, {transfer_batch_id}, {reference_type},
                {reference_id}, {reference_number}, {notes}, CURRENT_TIMESTAMP
             )
             RETURNING id, warehouse_id, product_id, movement_type, quantity, previous_stock,
                       new_stock, origin_movement_id, transfer_batch_id, reference_type,
                       reference_id, reference_number, notes,
                       to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at"
        )
        .insert_returning_as()
        .await?;
        row.map(StockMovementEntity::into_domain)
            .ok_or_else(|| StockError::Infrastructure("Unable to save stock movement".into()))
    }

    async fn find_paged(
        &self,
        warehouse_id: Uuid,
        product_id: Option<Uuid>,
        movement_type: Option<MovementType>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<StockMovement>, i64), StockError> {
        let connection = db::default_connection()?;
        let movement_type_text = movement_type.map(|value| value.as_str().to_owned());
        let count_sql = r#"SELECT COUNT(*) FROM stock_movements sm
            WHERE sm.warehouse_id = $1
              AND ($2::uuid IS NULL OR sm.product_id = $2)
              AND ($3::text IS NULL OR sm.movement_type = $3)"#;
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql.to_owned()))
            .bind(warehouse_id)
            .bind(product_id)
            .bind(movement_type_text.clone())
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let rows_sql = r#"SELECT sm.id, sm.warehouse_id, sm.product_id, sm.movement_type,
            sm.quantity, sm.previous_stock, sm.new_stock, sm.origin_movement_id,
            sm.transfer_batch_id, sm.reference_type, sm.reference_id,
            sm.reference_number, sm.notes,
            to_char(sm.created_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS created_at
            FROM stock_movements sm
            WHERE sm.warehouse_id = $1
              AND ($2::uuid IS NULL OR sm.product_id = $2)
              AND ($3::text IS NULL OR sm.movement_type = $3)
            ORDER BY sm.created_at DESC, sm.id DESC
            LIMIT $4 OFFSET $5"#;
        let offset = page * size;
        let rows: Vec<StockMovementEntity> = connection
            .query(AssertSqlSafe(rows_sql.to_owned()))
            .bind(warehouse_id)
            .bind(product_id)
            .bind(movement_type_text)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        Ok((rows.into_iter().map(StockMovementEntity::into_domain).collect(), total))
    }
}
