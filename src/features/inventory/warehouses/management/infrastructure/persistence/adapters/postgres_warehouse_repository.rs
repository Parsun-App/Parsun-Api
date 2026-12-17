use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use crate::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use crate::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;
use crate::features::inventory::warehouses::management::infrastructure::persistence::entities::warehouse_entity::WarehouseEntity;

const ASSOCIATED_EXPR: &str = r#"NOT (EXISTS (SELECT 1 FROM warehouse_stock ws2 WHERE ws2.warehouse_id = w.id) OR EXISTS (SELECT 1 FROM stock_movements sm2 WHERE sm2.warehouse_id = w.id) OR EXISTS (SELECT 1 FROM customer_warehouse_access cwa2 WHERE cwa2.warehouse_id = w.id) OR EXISTS (SELECT 1 FROM order_line_allocations ola2 WHERE ola2.warehouse_id = w.id) OR EXISTS (SELECT 1 FROM quote_allocations qa2 WHERE qa2.warehouse_id = w.id) OR EXISTS (SELECT 1 FROM invoice_line_allocations ila2 WHERE ila2.warehouse_id = w.id) OR EXISTS (SELECT 1 FROM return_line_allocations rla2 WHERE rla2.warehouse_id = w.id) OR EXISTS (SELECT 1 FROM purchase_line_allocations pla2 WHERE pla2.warehouse_id = w.id))"#;

#[derive(Clone, Default)]
pub struct PostgresWarehouseRepository;

impl PostgresWarehouseRepository {
    pub fn new() -> Self {
        Self
    }
}

impl WarehouseRepository for PostgresWarehouseRepository {
    async fn save(&self, warehouse: &Warehouse) -> Result<Warehouse, WarehouseError> {
        let id = warehouse.id();
        let code = warehouse.code();
        let name = warehouse.name();
        let address = warehouse.address();
        let state = warehouse.state();
        let municipality = warehouse.municipality();
        let postal_code = warehouse.postal_code();
        let active = warehouse.is_active();

        let row: Option<WarehouseEntity> = db::query!(
            "UPDATE warehouses
             SET name = {name}, address = {address}, state = {state},
                 municipality = {municipality}, postal_code = {postal_code},
                 active = {active}, updated_at = CURRENT_TIMESTAMP
             WHERE id = {id}
             RETURNING id, code, name, address, state, municipality, postal_code, active,
                       to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                       to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at"
        )
        .update_returning_as()
        .await?;

        if let Some(row) = row {
            return Ok(row.into_domain());
        }

        let row: Option<WarehouseEntity> = db::query!(
            "INSERT INTO warehouses (id, code, name, address, state, municipality, postal_code, active)
             VALUES ({id}, {code}, {name}, {address}, {state}, {municipality}, {postal_code}, {active})
             RETURNING id, code, name, address, state, municipality, postal_code, active,
                       to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                       to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at"
        )
        .insert_returning_as()
        .await?;

        row.map(WarehouseEntity::into_domain)
            .ok_or_else(|| WarehouseError::Infrastructure("Unable to save warehouse".into()))
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, WarehouseError> {
        let row: Option<WarehouseEntity> = db::query!(
            "SELECT id, code, name, address, state, municipality, postal_code, active,
                    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM warehouses WHERE id = {id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(WarehouseEntity::into_domain))
    }

    async fn exists_by_code(&self, code: &str) -> Result<bool, WarehouseError> {
        let count: i64 = db::query!(
            "SELECT COUNT(*) FROM warehouses WHERE lower(code) = lower({code})"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
        Ok(count > 0)
    }

    async fn has_associated_records(&self, id: Uuid) -> Result<bool, WarehouseError> {
        let sql = r#"SELECT COUNT(*) FROM (
            SELECT warehouse_id FROM warehouse_stock WHERE warehouse_id = $1
            UNION SELECT warehouse_id FROM stock_movements WHERE warehouse_id = $1
            UNION SELECT warehouse_id FROM customer_warehouse_access WHERE warehouse_id = $1
            UNION SELECT warehouse_id FROM order_line_allocations WHERE warehouse_id = $1
            UNION SELECT warehouse_id FROM quote_allocations WHERE warehouse_id = $1
            UNION SELECT warehouse_id FROM invoice_line_allocations WHERE warehouse_id = $1
            UNION SELECT warehouse_id FROM return_line_allocations WHERE warehouse_id = $1
            UNION SELECT warehouse_id FROM purchase_line_allocations WHERE warehouse_id = $1
        ) x"#;
        let connection = db::default_connection()?;
        let count: i64 = connection
            .query(AssertSqlSafe(sql.to_owned()))
            .bind(id)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count > 0)
    }

    async fn list(
        &self,
        search: Option<&str>,
        active: Option<bool>,
        delete_only: bool,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<(Warehouse, bool)>, i64), WarehouseError> {
        let search = search.map(str::to_owned);
        let mut where_sql = String::from(
            "WHERE ($1::text IS NULL OR w.name ILIKE '%' || $1 || '%' OR w.code ILIKE '%' || $1 || '%') AND ($2::boolean IS NULL OR w.active = $2)",
        );
        if delete_only {
            where_sql.push_str(&format!(" AND ({ASSOCIATED_EXPR})"));
        }
        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM warehouses w {where_sql}");
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(search.clone())
            .bind(active)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);

        #[derive(Debug, db::FromRow)]
        struct ListRow {
            id: Uuid,
            code: String,
            name: String,
            address: Option<String>,
            state: Option<String>,
            municipality: Option<String>,
            postal_code: Option<String>,
            active: bool,
            deletable: bool,
            created_at: String,
            updated_at: String,
        }

        let rows_sql = format!(
            "SELECT w.id, w.code, w.name, w.address, w.state, w.municipality, w.postal_code, w.active,
                    ({ASSOCIATED_EXPR}) AS deletable,
                    to_char(w.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(w.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM warehouses w {where_sql} ORDER BY {order} LIMIT $3 OFFSET $4"
        );
        let offset = page * size;
        let rows: Vec<ListRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(search)
            .bind(active)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        let result = rows
            .into_iter()
            .map(|row| {
                let warehouse = Warehouse::reconstitute(
                    row.id, row.code, row.name, row.address, row.state,
                    row.municipality, row.postal_code, row.active,
                    row.created_at, row.updated_at,
                );
                (warehouse, row.deletable)
            })
            .collect();
        Ok((result, total))
    }

    async fn options(&self, active: Option<bool>) -> Result<Vec<(Uuid, String)>, WarehouseError> {
        #[derive(Debug, db::FromRow)]
        struct OptionRow {
            id: Uuid,
            name: String,
        }
        let sql = r#"SELECT id, name FROM warehouses
            WHERE ($1::boolean IS NULL OR active = $1)
            ORDER BY name ASC"#;
        let connection = db::default_connection()?;
        let rows: Vec<OptionRow> = connection
            .query(AssertSqlSafe(sql.to_owned()))
            .bind(active)
            .select_as()
            .await?;
        Ok(rows.into_iter().map(|row| (row.id, row.name)).collect())
    }
}
