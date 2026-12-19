use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::movements::model::stock_movement_filter::StockMovementFilter;
use crate::features::inventory::warehouses::stock::application::movements::model::stock_movement_group_by::StockMovementGroupBy;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct StockMovementsQuery {
    pub warehouse_id: Option<String>,
    pub product_id: Option<String>,
    pub category_id: Option<String>,
    pub movement_type: Option<String>,
    pub search: Option<String>,
    pub page: Option<String>,
    pub size: Option<String>,
    pub group_by: Option<String>,
}

impl StockMovementsQuery {
    pub fn to_filter(&self) -> Result<StockMovementFilter, StockError> {
        let warehouse_ids = Self::uuid_list("warehouseId", self.warehouse_id.as_deref())?;
        let product_ids = Self::uuid_list("productId", self.product_id.as_deref())?;
        let category_ids = Self::uuid_list("categoryId", self.category_id.as_deref())?;
        let movement_types = Self::movement_types(self.movement_type.as_deref())?;
        let group_by = match Self::text(self.group_by.as_deref()) {
            Some(value) => StockMovementGroupBy::parse(&value).ok_or_else(|| {
                StockError::Validation(format!(
                    "Invalid value '{value}' for parameter 'groupBy'. Expected a valid grouping."
                ))
            })?,
            None => StockMovementGroupBy::None,
        };
        let page = Self::integer("page", self.page.as_deref(), 0)?;
        let size = Self::integer("size", self.size.as_deref(), 20)?;
        StockMovementFilter::new(
            warehouse_ids,
            product_ids,
            category_ids,
            movement_types,
            self.search.clone(),
            page,
            size,
            group_by,
        )
    }

    fn uuid_list(parameter: &str, raw: Option<&str>) -> Result<Vec<Uuid>, StockError> {
        let Some(value) = Self::text(raw) else {
            return Ok(Vec::new());
        };
        value
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(|item| {
                Uuid::parse_str(item).map_err(|_| {
                    StockError::Validation(format!(
                        "Invalid value '{item}' for parameter '{parameter}'. Expected a valid UUID."
                    ))
                })
            })
            .collect()
    }

    fn movement_types(raw: Option<&str>) -> Result<Vec<MovementType>, StockError> {
        let Some(value) = Self::text(raw) else {
            return Ok(Vec::new());
        };
        value
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(|item| {
                MovementType::parse(item).ok_or_else(|| {
                    StockError::Validation(format!(
                        "Invalid value '{item}' for parameter 'movementType'. Expected a valid movement type."
                    ))
                })
            })
            .collect()
    }

    fn integer(parameter: &str, raw: Option<&str>, default_value: i64) -> Result<i64, StockError> {
        let Some(value) = Self::text(raw) else {
            return Ok(default_value);
        };
        value.parse::<i64>().map_err(|_| {
            StockError::Validation(format!(
                "Invalid value '{value}' for parameter '{parameter}'. Expected a valid whole number."
            ))
        })
    }

    fn text(raw: Option<&str>) -> Option<String> {
        let raw = raw?;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        }
    }
}

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct WarehouseMovementsQuery {
    pub product_id: Option<String>,
    pub movement_type: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}

pub struct WarehouseMovementParams {
    pub warehouse_id: Uuid,
    pub product_id: Option<Uuid>,
    pub movement_type: Option<MovementType>,
    pub page: i64,
    pub size: i64,
}

impl WarehouseMovementsQuery {
    pub fn to_params(&self, warehouse_id_raw: String) -> Result<WarehouseMovementParams, StockError> {
        let warehouse_id = Uuid::parse_str(&warehouse_id_raw)
            .map_err(|_| StockError::Validation(format!("Invalid warehouse id: {warehouse_id_raw}")))?;
        let product_id = match trim_text(self.product_id.as_deref()) {
            Some(value) => Some(
                Uuid::parse_str(&value).map_err(|_| StockError::Validation(format!("Invalid product id: {value}")))?,
            ),
            None => None,
        };
        let movement_type = match trim_text(self.movement_type.as_deref()) {
            Some(value) => Some(
                MovementType::parse(&value)
                    .ok_or_else(|| StockError::Validation(format!("Invalid movement type: {value}")))?,
            ),
            None => None,
        };
        Ok(WarehouseMovementParams {
            warehouse_id,
            product_id,
            movement_type,
            page: self.page.unwrap_or(0),
            size: self.size.unwrap_or(20),
        })
    }
}

fn trim_text(raw: Option<&str>) -> Option<String> {
    let raw = raw?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}
