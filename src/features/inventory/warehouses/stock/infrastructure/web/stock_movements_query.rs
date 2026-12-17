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
    pub movement_type: Option<String>,
    pub search: Option<String>,
    pub page: Option<String>,
    pub size: Option<String>,
    pub group_by: Option<String>,
}

impl StockMovementsQuery {
    pub fn to_filter(&self) -> Result<StockMovementFilter, StockError> {
        let warehouse_id = Self::uuid("warehouseId", self.warehouse_id.as_deref())?;
        let product_id = Self::uuid("productId", self.product_id.as_deref())?;
        let movement_type = match Self::text(self.movement_type.as_deref()) {
            Some(value) => Some(MovementType::parse(&value).ok_or_else(|| {
                StockError::Validation(format!(
                    "Invalid value '{value}' for parameter 'movementType'. Expected a valid movement type."
                ))
            })?),
            None => None,
        };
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
            warehouse_id,
            product_id,
            movement_type,
            self.search.clone(),
            page,
            size,
            group_by,
        )
    }

    fn uuid(parameter: &str, raw: Option<&str>) -> Result<Option<Uuid>, StockError> {
        let Some(value) = Self::text(raw) else {
            return Ok(None);
        };
        Uuid::parse_str(&value).map(Some).map_err(|_| {
            StockError::Validation(format!(
                "Invalid value '{value}' for parameter '{parameter}'. Expected a valid UUID."
            ))
        })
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
