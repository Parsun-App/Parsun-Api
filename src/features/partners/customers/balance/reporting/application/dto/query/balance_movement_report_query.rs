use laravel::prelude::*;
use uuid::Uuid;

use crate::features::partners::customers::balance::reporting::application::ReportError;

pub const ALLOWED_MOVEMENT_KINDS: &[&str] = &[
    "ADVANCED",
    "RETURNS",
    "PAYMENTS",
    "INVOICES",
    "REFUND",
    "CREDIT_NOTE",
    "DEBIT_NOTE",
    "MANUAL",
];

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct BalanceMovementReportQueryParams {
    pub customer_id: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub number: Option<String>,
    pub reference: Option<String>,
    pub amount: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct BalanceMovementReportQuery {
    pub customer_id: Option<Uuid>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub kinds: Vec<String>,
    pub number: Option<String>,
    pub reference: Option<String>,
    pub amount: Option<f64>,
}

fn optional_text(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim).filter(|value| !value.is_empty()).map(str::to_owned)
}

fn parse_kinds(raw: Option<&str>) -> Result<Vec<String>, ReportError> {
    let Some(raw) = optional_text(raw) else {
        return Ok(Vec::new());
    };
    raw.split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            let kind = value.to_uppercase();
            if ALLOWED_MOVEMENT_KINDS.contains(&kind.as_str()) {
                Ok(kind)
            } else {
                Err(ReportError::Validation(format!(
                    "Invalid value '{value}' for parameter 'type'. Expected a valid balance movement type."
                )))
            }
        })
        .collect()
}

impl BalanceMovementReportQueryParams {
    pub fn to_query(&self) -> Result<BalanceMovementReportQuery, ReportError> {
        let customer_id = match optional_text(self.customer_id.as_deref()) {
            Some(value) => Some(Uuid::parse_str(&value).map_err(|_| {
                ReportError::Validation(format!(
                    "Invalid value '{value}' for parameter 'customerId'. Expected a valid UUID."
                ))
            })?),
            None => None,
        };
        let amount = match self.amount {
            Some(value) if !value.is_finite() || value < 0.0 => {
                return Err(ReportError::Validation(
                    "Parameter 'amount' must be a non-negative number.".into(),
                ));
            }
            Some(value) => Some(value),
            None => None,
        };
        Ok(BalanceMovementReportQuery {
            customer_id,
            date_from: optional_text(self.date_from.as_deref()),
            date_to: optional_text(self.date_to.as_deref()),
            kinds: parse_kinds(self.kind.as_deref())?,
            number: optional_text(self.number.as_deref()),
            reference: optional_text(self.reference.as_deref()),
            amount,
        })
    }
}
