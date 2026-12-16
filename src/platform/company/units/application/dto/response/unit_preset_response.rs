use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitPresetResponse {
    pub code: String,
    pub label: String,
    pub units: Vec<String>,
}
