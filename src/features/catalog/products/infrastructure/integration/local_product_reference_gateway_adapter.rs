use std::collections::HashSet;

use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#out::product_reference_gateway::ProductReferenceGateway;
use crate::features::catalog::products::domain::exceptions::ProductError;

#[derive(Debug, db::FromRow)]
struct IdRow {
    id: Uuid,
}

pub struct LocalProductReferenceGatewayAdapter;

impl LocalProductReferenceGatewayAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl ProductReferenceGateway for LocalProductReferenceGatewayAdapter {
    async fn find_referenced_product_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<HashSet<Uuid>, ProductError> {
        if ids.is_empty() {
            return Ok(HashSet::new());
        }
        let placeholders = ids
            .iter()
            .enumerate()
            .map(|(index, _)| format!("${}", index + 1))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT product_id AS id FROM order_lines WHERE product_id IN ({placeholders})
             UNION SELECT product_id AS id FROM invoice_lines WHERE product_id IN ({placeholders})
             UNION SELECT product_id AS id FROM return_lines WHERE product_id IN ({placeholders})
             UNION SELECT product_id AS id FROM warehouse_stock WHERE product_id IN ({placeholders})
             UNION SELECT product_id AS id FROM stock_movements WHERE product_id IN ({placeholders})"
        );
        let connection = db::default_connection()?;
        let mut query = connection.query(AssertSqlSafe(sql));
        for id in ids {
            query = query.bind(*id);
        }
        let rows: Vec<IdRow> = query.select_as().await?;
        Ok(rows.into_iter().map(|row| row.id).collect())
    }
}
