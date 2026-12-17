use serde::Serialize;
use uuid::Uuid;

use crate::features::partners::customers::warehouse_access::domain::entity::customer_warehouse_access::CustomerWarehouseAccess;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerWarehouseAccessResponse {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub warehouse_id: Uuid,
    pub warehouse_name: String,
}

impl CustomerWarehouseAccessResponse {
    pub fn from(access: &CustomerWarehouseAccess, warehouse_name: String) -> Self {
        Self {
            id: access.id,
            customer_id: access.customer_id,
            warehouse_id: access.warehouse_id,
            warehouse_name,
        }
    }
}
