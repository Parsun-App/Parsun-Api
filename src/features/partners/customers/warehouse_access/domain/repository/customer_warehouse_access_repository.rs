use uuid::Uuid;

use crate::features::partners::customers::warehouse_access::application::exceptions::customer_warehouse_access_not_found_exception::WarehouseAccessError;
use crate::features::partners::customers::warehouse_access::application::ports::r#out::model::warehouse_snapshot::WarehouseSnapshot;
use crate::features::partners::customers::warehouse_access::domain::entity::customer_warehouse_access::CustomerWarehouseAccess;

#[allow(async_fn_in_trait)]
pub trait CustomerWarehouseAccessRepository {
    async fn save(&self, access: &CustomerWarehouseAccess) -> Result<CustomerWarehouseAccess, WarehouseAccessError>;
    async fn find_by_customer_and_warehouse(
        &self,
        customer_id: Uuid,
        warehouse_id: Uuid,
    ) -> Result<Option<CustomerWarehouseAccess>, WarehouseAccessError>;
    async fn find_by_customer(&self, customer_id: Uuid) -> Result<Vec<CustomerWarehouseAccess>, WarehouseAccessError>;
    async fn delete(&self, access: &CustomerWarehouseAccess) -> Result<(), WarehouseAccessError>;
    async fn exists(&self, customer_id: Uuid, warehouse_id: Uuid) -> Result<bool, WarehouseAccessError>;
    async fn find_warehouse(&self, warehouse_id: Uuid) -> Result<Option<WarehouseSnapshot>, WarehouseAccessError>;
}
