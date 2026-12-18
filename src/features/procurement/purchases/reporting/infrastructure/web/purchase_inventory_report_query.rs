use laravel::prelude::*;
use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_filter::{
    PurchaseInventoryGroupBy, PurchaseInventoryReportFilter,
};

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct PurchaseInventoryReportQuery {
    pub warehouse_id: Option<String>,
    pub category_id: Option<String>,
    pub search: Option<String>,
    pub group_by: Option<String>,
}

fn parse_uuid_list(raw: Option<String>) -> Result<Vec<Uuid>, PurchaseError> {
    let Some(raw) = raw else {
        return Ok(Vec::new());
    };
    let mut result = Vec::new();
    for value in raw.split(',') {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            continue;
        }
        let id = Uuid::parse_str(trimmed).map_err(|_| PurchaseError::Validation(format!("Invalid id: {trimmed}")))?;
        result.push(id);
    }
    Ok(result)
}

fn parse_group_by(raw: Option<String>) -> Result<PurchaseInventoryGroupBy, PurchaseError> {
    match raw.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(PurchaseInventoryGroupBy::Warehouse),
        Some(value) => PurchaseInventoryGroupBy::parse(value).ok_or_else(|| {
            PurchaseError::Validation(format!(
                "Invalid value '{value}' for parameter 'groupBy'. Expected 'warehouse' or 'product'."
            ))
        }),
    }
}

impl PurchaseInventoryReportQuery {
    pub fn to_filter(&self) -> Result<PurchaseInventoryReportFilter, PurchaseError> {
        let warehouse_ids = parse_uuid_list(self.warehouse_id.clone())?;
        let category_ids = parse_uuid_list(self.category_id.clone())?;
        let group_by = parse_group_by(self.group_by.clone())?;
        Ok(
            PurchaseInventoryReportFilter::new(warehouse_ids, category_ids, self.search.clone())
                .with_group_by(group_by),
        )
    }
}
