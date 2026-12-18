use laravel::prelude::*;
use uuid::Uuid;

use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::{
    StockGroupBy, StockPdfQuery,
};

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct StockReportQueryParams {
    pub warehouse_id: Option<String>,
    pub category_id: Option<String>,
    pub with_stock: Option<bool>,
    pub low_stock: Option<bool>,
    pub group_by: Option<String>,
}

fn parse_uuid_list(raw: Option<String>, parameter: &str) -> Result<Vec<Uuid>, ReportError> {
    let Some(raw) = raw else {
        return Ok(Vec::new());
    };
    let mut result = Vec::new();
    for value in raw.split(',') {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            continue;
        }
        let id = Uuid::parse_str(trimmed).map_err(|_| {
            ReportError::Validation(format!(
                "Invalid value '{trimmed}' for parameter '{parameter}'. Expected a valid UUID."
            ))
        })?;
        result.push(id);
    }
    Ok(result)
}

fn parse_group_by(raw: Option<String>) -> Result<StockGroupBy, ReportError> {
    match raw.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(StockGroupBy::Warehouse),
        Some(value) => StockGroupBy::parse(value).ok_or_else(|| {
            ReportError::Validation(format!(
                "Invalid value '{value}' for parameter 'groupBy'. Expected 'warehouse' or 'product'."
            ))
        }),
    }
}

impl StockReportQueryParams {
    pub fn to_query(&self) -> Result<StockPdfQuery, ReportError> {
        Ok(StockPdfQuery {
            warehouse_ids: parse_uuid_list(self.warehouse_id.clone(), "warehouseId")?,
            category_ids: parse_uuid_list(self.category_id.clone(), "categoryId")?,
            with_stock: self.with_stock,
            low_stock: self.low_stock,
            group_by: parse_group_by(self.group_by.clone())?,
        })
    }
}
