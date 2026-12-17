use laravel::db;
use uuid::Uuid;

use crate::features::sales::quotes::application::dto::response::quote_warehouse_response::QuoteWarehouseResponse;
use crate::features::sales::quotes::domain::exceptions::QuoteError;

pub struct GetWarehousesForQuoteUseCase;

#[derive(Debug, db::FromRow)]
struct WarehouseRow {
    id: Uuid,
    name: String,
    location: String,
}

impl GetWarehousesForQuoteUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, customer_id: Uuid) -> Result<Vec<QuoteWarehouseResponse>, QuoteError> {
        let rows: Vec<WarehouseRow> = db::query!(
            "SELECT w.id, w.name, w.address AS location
             FROM warehouses w
             JOIN customer_warehouse_access cwa ON cwa.warehouse_id = w.id
             WHERE cwa.customer_id = {customer_id}
             ORDER BY w.name"
        )
        .select_as()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| QuoteWarehouseResponse {
                id: row.id.to_string(),
                name: row.name,
                location: row.location,
            })
            .collect())
    }
}
