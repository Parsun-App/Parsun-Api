use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompanySettingsResponse {
    pub units_enabled: bool,
    pub sell_by_lot_enabled: bool,
}
