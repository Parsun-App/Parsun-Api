use laravel::db;
use uuid::Uuid;

use crate::features::partners::customers::warehouse_access::application::exceptions::customer_warehouse_access_not_found_exception::WarehouseAccessError;
use crate::features::partners::customers::warehouse_access::application::ports::r#out::model::warehouse_snapshot::WarehouseSnapshot;
use crate::features::partners::customers::warehouse_access::domain::entity::customer_warehouse_access::CustomerWarehouseAccess;
use crate::features::partners::customers::warehouse_access::domain::repository::customer_warehouse_access_repository::CustomerWarehouseAccessRepository;

#[derive(Debug, db::FromRow)]
struct AccessRow {
    id: Uuid,
    customer_id: Uuid,
    warehouse_id: Uuid,
    granted_at: String,
    granted_by: Uuid,
}

impl AccessRow {
    fn into_domain(self) -> CustomerWarehouseAccess {
        CustomerWarehouseAccess::reconstitute(
            self.id,
            self.customer_id,
            self.warehouse_id,
            self.granted_at,
            self.granted_by,
        )
    }
}

#[derive(Debug, db::FromRow)]
struct WarehouseRow {
    id: Uuid,
    name: String,
}

#[derive(Clone, Default)]
pub struct PostgresCustomerWarehouseAccessRepository;

impl PostgresCustomerWarehouseAccessRepository {
    pub fn new() -> Self {
        Self
    }
}

impl CustomerWarehouseAccessRepository for PostgresCustomerWarehouseAccessRepository {
    async fn save(&self, access: &CustomerWarehouseAccess) -> Result<CustomerWarehouseAccess, WarehouseAccessError> {
        let id = access.id;
        let customer_id = access.customer_id;
        let warehouse_id = access.warehouse_id;
        let granted_by = access.granted_by;
        let row: Option<AccessRow> = db::query!(
            "INSERT INTO customer_warehouse_access (id, customer_id, warehouse_id, granted_at, granted_by) \
             VALUES ({id}, {customer_id}, {warehouse_id}, CURRENT_TIMESTAMP, {granted_by}) \
             RETURNING id, customer_id, warehouse_id, \
                       to_char(granted_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS granted_at, granted_by"
        )
        .insert_returning_as()
        .await?;
        row.map(AccessRow::into_domain)
            .ok_or_else(|| WarehouseAccessError::Infrastructure("Unable to save warehouse access".into()))
    }

    async fn find_by_customer_and_warehouse(
        &self,
        customer_id: Uuid,
        warehouse_id: Uuid,
    ) -> Result<Option<CustomerWarehouseAccess>, WarehouseAccessError> {
        let row: Option<AccessRow> = db::query!(
            "SELECT id, customer_id, warehouse_id, \
                    to_char(granted_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS granted_at, granted_by \
             FROM customer_warehouse_access \
             WHERE customer_id = {customer_id} AND warehouse_id = {warehouse_id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(AccessRow::into_domain))
    }

    async fn find_by_customer(&self, customer_id: Uuid) -> Result<Vec<CustomerWarehouseAccess>, WarehouseAccessError> {
        let rows: Vec<AccessRow> = db::query!(
            "SELECT id, customer_id, warehouse_id, \
                    to_char(granted_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS granted_at, granted_by \
             FROM customer_warehouse_access WHERE customer_id = {customer_id}"
        )
        .select_as()
        .await?;
        Ok(rows.into_iter().map(AccessRow::into_domain).collect())
    }

    async fn delete(&self, access: &CustomerWarehouseAccess) -> Result<(), WarehouseAccessError> {
        let id = access.id;
        db::query!("DELETE FROM customer_warehouse_access WHERE id = {id}")
            .delete()
            .await?;
        Ok(())
    }

    async fn exists(&self, customer_id: Uuid, warehouse_id: Uuid) -> Result<bool, WarehouseAccessError> {
        let exists: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM customer_warehouse_access \
             WHERE customer_id = {customer_id} AND warehouse_id = {warehouse_id})"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
        Ok(exists)
    }

    async fn find_warehouse(&self, warehouse_id: Uuid) -> Result<Option<WarehouseSnapshot>, WarehouseAccessError> {
        let row: Option<WarehouseRow> = db::query!(
            "SELECT id, name FROM warehouses WHERE id = {warehouse_id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(|row| WarehouseSnapshot {
            id: row.id,
            name: row.name,
        }))
    }
}
