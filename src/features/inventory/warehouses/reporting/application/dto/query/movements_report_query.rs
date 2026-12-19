use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::movements_pdf_query::MovementsPdfQuery;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct MovementsReportQueryParams {
    pub warehouse_id: Option<String>,
    pub product_id: Option<String>,
    pub category_id: Option<String>,
    pub movement_type: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

impl MovementsReportQueryParams {
    pub fn to_query(&self) -> Result<MovementsPdfQuery, ReportError> {
        Ok(MovementsPdfQuery {
            warehouse_ids: parse_uuid_list(self.warehouse_id.as_deref(), "warehouseId")?,
            product_id: parse_optional_uuid(self.product_id.as_deref(), "productId")?,
            category_ids: parse_uuid_list(self.category_id.as_deref(), "categoryId")?,
            movement_types: parse_movement_type_list(self.movement_type.as_deref())?,
            date_from: optional_text(self.date_from.as_deref()),
            date_to: optional_text(self.date_to.as_deref()),
        })
    }
}

fn parse_uuid_list(raw: Option<&str>, parameter: &str) -> Result<Vec<Uuid>, ReportError> {
    let Some(raw) = optional_text(raw) else {
        return Ok(Vec::new());
    };
    raw.split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            Uuid::parse_str(value).map_err(|_| {
                ReportError::Validation(format!(
                    "Invalid value '{value}' for parameter '{parameter}'. Expected a valid UUID."
                ))
            })
        })
        .collect()
}

fn parse_optional_uuid(raw: Option<&str>, parameter: &str) -> Result<Option<Uuid>, ReportError> {
    let Some(value) = optional_text(raw) else {
        return Ok(None);
    };
    Uuid::parse_str(&value).map(Some).map_err(|_| {
        ReportError::Validation(format!(
            "Invalid value '{value}' for parameter '{parameter}'. Expected a valid UUID."
        ))
    })
}

fn parse_movement_type_list(raw: Option<&str>) -> Result<Vec<MovementType>, ReportError> {
    let Some(raw) = optional_text(raw) else {
        return Ok(Vec::new());
    };
    raw.split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            MovementType::parse(value).ok_or_else(|| {
                ReportError::Validation(format!(
                    "Invalid value '{value}' for parameter 'movementType'. Expected a valid movement type."
                ))
            })
        })
        .collect()
}

fn optional_text(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim).filter(|value| !value.is_empty()).map(str::to_owned)
}
