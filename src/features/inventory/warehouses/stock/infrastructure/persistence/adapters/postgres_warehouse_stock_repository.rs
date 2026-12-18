use laravel::db::{self, AssertSqlSafe};
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::domain::entity::warehouse_stock::WarehouseStock;
use crate::features::inventory::warehouses::stock::domain::repository::warehouse_stock_repository::{
    WarehouseStockEntry, WarehouseStockRepository,
};
use crate::features::inventory::warehouses::stock::infrastructure::persistence::entities::warehouse_stock_entity::WarehouseStockEntity;

#[derive(Clone, Default)]
pub struct PostgresWarehouseStockRepository;

impl PostgresWarehouseStockRepository {
    pub fn new() -> Self {
        Self
    }
}

impl WarehouseStockRepository for PostgresWarehouseStockRepository {
    async fn save(&self, stock: &WarehouseStock) -> Result<WarehouseStock, StockError> {
        let id = stock.id();
        let quantity = stock.quantity();
        let reserved = stock.reserved();
        let minimum_stock = stock.minimum_stock();
        let touched = stock.touched();

        let row: Option<WarehouseStockEntity> = db::query!(
            "UPDATE warehouse_stock
             SET quantity = {quantity}, reserved = {reserved}, minimum_stock = {minimum_stock},
                 updated_at = CURRENT_TIMESTAMP,
                 last_movement_at = CASE WHEN {touched} THEN CURRENT_TIMESTAMP ELSE last_movement_at END
             WHERE id = {id}
             RETURNING id, warehouse_id, product_id, quantity, reserved, minimum_stock,
                       to_char(last_movement_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS last_movement_at,
                       to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at"
        )
        .update_returning_as()
        .await?;
        if let Some(row) = row {
            return Ok(row.into_domain());
        }

        let warehouse_id = stock.warehouse_id();
        let product_id = stock.product_id();
        let row: Option<WarehouseStockEntity> = db::query!(
            "INSERT INTO warehouse_stock (id, warehouse_id, product_id, quantity, reserved, minimum_stock, last_movement_at, updated_at)
             VALUES ({id}, {warehouse_id}, {product_id}, {quantity}, {reserved}, {minimum_stock}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
             RETURNING id, warehouse_id, product_id, quantity, reserved, minimum_stock,
                       to_char(last_movement_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS last_movement_at,
                       to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at"
        )
        .insert_returning_as()
        .await?;
        row.map(WarehouseStockEntity::into_domain)
            .ok_or_else(|| StockError::Infrastructure("Unable to save warehouse stock".into()))
    }

    async fn exists_by_warehouse_id_and_product_id(
        &self,
        warehouse_id: Uuid,
        product_id: Uuid,
    ) -> Result<bool, StockError> {
        let count: i64 = db::query!(
            "SELECT COUNT(*) FROM warehouse_stock WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
        Ok(count > 0)
    }

    async fn find_by_warehouse_id_and_product_id_for_update(
        &self,
        warehouse_id: Uuid,
        product_id: Uuid,
    ) -> Result<Option<WarehouseStock>, StockError> {
        let row: Option<WarehouseStockEntity> = db::query!(
            "SELECT id, warehouse_id, product_id, quantity, reserved, minimum_stock,
                    to_char(last_movement_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS last_movement_at,
                    to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM warehouse_stock
             WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}
             FOR UPDATE"
        )
        .select_one_as()
        .await?;
        Ok(row.map(WarehouseStockEntity::into_domain))
    }

    async fn find_or_create_by_warehouse_id_and_product_id_for_update(
        &self,
        warehouse_id: Uuid,
        product_id: Uuid,
    ) -> Result<WarehouseStock, StockError> {
        let id = Uuid::new_v4();
        db::query!(
            "INSERT INTO warehouse_stock (id, warehouse_id, product_id, quantity, reserved, minimum_stock, last_movement_at, updated_at)
             VALUES ({id}, {warehouse_id}, {product_id}, 0, 0, 0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
             ON CONFLICT (warehouse_id, product_id) DO NOTHING"
        )
        .insert()
        .await?;
        self.find_by_warehouse_id_and_product_id_for_update(warehouse_id, product_id)
            .await?
            .ok_or_else(|| StockError::Infrastructure("Stock row was not available after creation".into()))
    }

    async fn find_by_warehouse_id_paged(
        &self,
        warehouse_id: Uuid,
        page: i64,
        size: i64,
    ) -> Result<(Vec<WarehouseStockEntry>, i64), StockError> {
        #[derive(Debug, db::FromRow)]
        struct PageRow {
            id: Uuid,
            warehouse_id: Uuid,
            product_id: Uuid,
            quantity: Decimal,
            reserved: Decimal,
            minimum_stock: Decimal,
            last_movement_at: String,
            updated_at: String,
            product_code: String,
            product_name: String,
            composite: bool,
        }
        let connection = db::default_connection()?;
        let total: i64 = connection
            .query(AssertSqlSafe(
                "SELECT COUNT(*) FROM warehouse_stock WHERE warehouse_id = $1".to_owned(),
            ))
            .bind(warehouse_id)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let sql = r#"SELECT ws.id, ws.warehouse_id, ws.product_id, ws.quantity, ws.reserved, ws.minimum_stock,
            to_char(ws.last_movement_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS last_movement_at,
            to_char(ws.updated_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS updated_at,
            COALESCE(p.code, 'UNKNOWN') AS product_code,
            COALESCE(p.name, 'Unknown') AS product_name,
            COALESCE(p.composite, false) AS composite
            FROM warehouse_stock ws
            LEFT JOIN products p ON p.id = ws.product_id
            WHERE ws.warehouse_id = $1
            ORDER BY ws.product_id ASC
            LIMIT $2 OFFSET $3"#;
        let offset = page * size;
        let rows: Vec<PageRow> = connection
            .query(AssertSqlSafe(sql.to_owned()))
            .bind(warehouse_id)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        let entries = rows
            .into_iter()
            .map(|row| WarehouseStockEntry {
                stock: WarehouseStock::reconstitute(
                    row.id,
                    row.warehouse_id,
                    row.product_id,
                    row.quantity,
                    row.reserved,
                    row.minimum_stock,
                    row.last_movement_at,
                    row.updated_at,
                ),
                product_code: row.product_code,
                product_name: row.product_name,
                composite: row.composite,
            })
            .collect();
        Ok((entries, total))
    }
}
