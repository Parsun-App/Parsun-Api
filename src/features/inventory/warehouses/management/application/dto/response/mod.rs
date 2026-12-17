pub mod warehouse_detail_response;
pub mod warehouse_list_response;
pub mod warehouse_option_response;

use uuid::Uuid;

use crate::features::inventory::warehouses::management::application::dto::response::warehouse_detail_response::WarehouseDetailResponse;
use crate::features::inventory::warehouses::management::application::dto::response::warehouse_list_response::WarehouseListResponse;
use crate::features::inventory::warehouses::management::application::dto::response::warehouse_option_response::WarehouseOptionResponse;
use crate::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;

pub struct WarehouseMapper;

impl WarehouseMapper {
    pub fn to_detail(warehouse: &Warehouse, deletable: bool) -> WarehouseDetailResponse {
        WarehouseDetailResponse {
            id: warehouse.id(),
            code: warehouse.code().to_owned(),
            name: warehouse.name().to_owned(),
            address: warehouse.address().map(str::to_owned),
            state: warehouse.state().map(str::to_owned),
            municipality: warehouse.municipality().map(str::to_owned),
            postal_code: warehouse.postal_code().map(str::to_owned),
            active: warehouse.is_active(),
            deletable,
            created_at: warehouse.created_at().to_owned(),
            updated_at: warehouse.updated_at().to_owned(),
        }
    }

    pub fn to_list(warehouse: &Warehouse, deletable: bool) -> WarehouseListResponse {
        WarehouseListResponse {
            id: warehouse.id(),
            code: warehouse.code().to_owned(),
            name: warehouse.name().to_owned(),
            state: warehouse.state().map(str::to_owned),
            municipality: warehouse.municipality().map(str::to_owned),
            active: warehouse.is_active(),
            deletable,
            created_at: warehouse.created_at().to_owned(),
        }
    }

    pub fn to_option(id: Uuid, name: &str) -> WarehouseOptionResponse {
        WarehouseOptionResponse { id, name: name.to_owned() }
    }
}
