use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::procurement::purchases::application::ports::out::purchase_supplier_gateway::{
    PurchaseSupplierGateway, SupplierEntry,
};
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[derive(Clone, Default)]
pub struct LocalPurchaseSupplierGatewayAdapter;

impl LocalPurchaseSupplierGatewayAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl PurchaseSupplierGateway for LocalPurchaseSupplierGatewayAdapter {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<SupplierEntry>, PurchaseError> {
        #[derive(Debug, db::FromRow)]
        struct SupplierRow {
            id: Uuid,
            legal_name: String,
            rif: String,
        }
        let row: Option<SupplierRow> = db::query!(
            "SELECT id, legal_name, rif FROM suppliers WHERE id = {id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(|row| SupplierEntry {
            id: row.id,
            name: row.legal_name,
            rif: row.rif,
        }))
    }

    async fn credit_days(&self, id: Uuid) -> Result<i32, PurchaseError> {
        let days: Option<i32> =
            db::query!("SELECT COALESCE(credit_days, 0) AS credit_days FROM suppliers WHERE id = {id}")
                .scalar::<i32>()
                .await?;
        Ok(days.unwrap_or(0))
    }

    async fn find_by_ids(&self, ids: &[Uuid]) -> Result<Vec<SupplierEntry>, PurchaseError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders: Vec<String> = (0..ids.len()).map(|i| format!("${}", i + 1)).collect();
        let sql = format!(
            "SELECT id, legal_name, rif FROM suppliers WHERE id IN ({})",
            placeholders.join(", ")
        );
        #[derive(Debug, db::FromRow)]
        struct SupplierRow {
            id: Uuid,
            legal_name: String,
            rif: String,
        }
        let connection = db::default_connection()?;
        let mut query = connection.query(AssertSqlSafe(sql));
        for id in ids {
            query = query.bind(*id);
        }
        let rows: Vec<SupplierRow> = query.select_as().await?;
        Ok(rows
            .into_iter()
            .map(|row| SupplierEntry {
                id: row.id,
                name: row.legal_name,
                rif: row.rif,
            })
            .collect())
    }
}
