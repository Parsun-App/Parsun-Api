use laravel::prelude::*;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::queries::model::stock_overview_filter::StockOverviewFilter;
use crate::features::inventory::warehouses::stock::application::queries::model::stock_overview_group_by::StockOverviewGroupBy;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct StockOverviewQuery {
    pub warehouse_id: Option<String>,
    pub category_id: Option<String>,
    pub product_id: Option<String>,
    pub with_stock: Option<bool>,
    pub search: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub group_by: Option<String>,
}

fn parse_optional_uuid(raw: Option<String>, parameter: &str) -> Result<Option<Uuid>, StockError> {
    match raw.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => Uuid::parse_str(value).map(Some).map_err(|_| {
            StockError::Validation(format!(
                "Invalid value '{value}' for parameter '{parameter}'. Expected a valid UUID."
            ))
        }),
        None => Ok(None),
    }
}

impl StockOverviewQuery {
    pub fn to_filter(&self) -> Result<StockOverviewFilter, StockError> {
        let warehouse_id = parse_optional_uuid(self.warehouse_id.clone(), "warehouseId")?;
        let category_id = parse_optional_uuid(self.category_id.clone(), "categoryId")?;
        let product_id = parse_optional_uuid(self.product_id.clone(), "productId")?;
        let group_by = match self
            .group_by
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(value) => StockOverviewGroupBy::parse(value)
                .ok_or_else(|| StockError::Validation(format!("Invalid grouping: {value}")))?,
            None => StockOverviewGroupBy::None,
        };
        StockOverviewFilter::new(
            warehouse_id,
            category_id,
            self.search.clone(),
            self.page.unwrap_or(0),
            self.size.unwrap_or(10),
            group_by,
        )
        .map(|filter| filter.with_product_id(product_id))
        .map(|filter| filter.with_in_stock_only(self.with_stock.unwrap_or(false)))
    }
}
