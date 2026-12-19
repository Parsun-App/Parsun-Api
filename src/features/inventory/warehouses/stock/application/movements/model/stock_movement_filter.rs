use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::movements::model::stock_movement_group_by::StockMovementGroupBy;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;

#[derive(Debug, Clone)]
pub struct StockMovementFilter {
    pub warehouse_ids: Vec<Uuid>,
    pub product_ids: Vec<Uuid>,
    pub category_ids: Vec<Uuid>,
    pub movement_types: Vec<MovementType>,
    pub search: String,
    pub page: i64,
    pub size: i64,
    pub group_by: StockMovementGroupBy,
}

impl StockMovementFilter {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        warehouse_ids: Vec<Uuid>,
        product_ids: Vec<Uuid>,
        category_ids: Vec<Uuid>,
        movement_types: Vec<MovementType>,
        search: Option<String>,
        page: i64,
        size: i64,
        group_by: StockMovementGroupBy,
    ) -> Result<Self, StockError> {
        if page < 0 {
            return Err(StockError::Validation("Page must be zero or greater".into()));
        }
        if !(1..=200).contains(&size) {
            return Err(StockError::Validation("Size must be between 1 and 200".into()));
        }
        let search = search.unwrap_or_default().trim().to_owned();
        if search.chars().count() > 200 {
            return Err(StockError::Validation("Search must not exceed 200 characters".into()));
        }
        Ok(Self {
            warehouse_ids,
            product_ids,
            category_ids,
            movement_types,
            search,
            page,
            size,
            group_by,
        })
    }
}
