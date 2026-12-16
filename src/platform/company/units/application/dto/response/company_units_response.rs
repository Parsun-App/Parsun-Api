use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitOption {
    pub code: String,
    pub label: String,
    pub symbol: String,
    pub kind: String,
    pub allows_decimals: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompanyUnitsResponse {
    pub preset: String,
    pub enabled_units: Vec<String>,
    pub available_units: Vec<UnitOption>,
}
