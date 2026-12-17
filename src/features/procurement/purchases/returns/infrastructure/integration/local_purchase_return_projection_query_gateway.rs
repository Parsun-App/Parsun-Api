use laravel::db;
use uuid::Uuid;

use crate::features::procurement::purchases::returns::application::ports::out::purchase_return_projection_query_gateway::{
    PurchaseLabels, PurchaseReturnProjectionQueryGateway,
};
use crate::features::procurement::purchases::returns::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;

#[derive(Clone, Default)]
pub struct LocalPurchaseReturnProjectionQueryGateway;

impl LocalPurchaseReturnProjectionQueryGateway {
    pub fn new() -> Self {
        Self
    }
}

impl PurchaseReturnProjectionQueryGateway for LocalPurchaseReturnProjectionQueryGateway {
    async fn find_purchase(&self, purchase_id: Uuid) -> Result<Option<PurchaseLabels>, PurchaseReturnError> {
        #[derive(Debug, db::FromRow)]
        struct PurchaseLabelsRow {
            purchase_number: String,
            supplier_name: Option<String>,
            supplier_rif: Option<String>,
        }
        let row: Option<PurchaseLabelsRow> = db::query!(
            "SELECT purchase_number, supplier_name, supplier_rif FROM purchases WHERE id = {purchase_id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(|row| PurchaseLabels {
            number: row.purchase_number,
            supplier_name: row.supplier_name.unwrap_or_default(),
            supplier_rif: row.supplier_rif.unwrap_or_default(),
        }))
    }

    async fn find_warehouse_name(&self, warehouse_id: Uuid) -> Result<Option<String>, PurchaseReturnError> {
        let name: Option<String> = db::query!(
            "SELECT name FROM warehouses WHERE id = {warehouse_id}"
        )
        .scalar::<String>()
        .await?;
        Ok(name)
    }
}
