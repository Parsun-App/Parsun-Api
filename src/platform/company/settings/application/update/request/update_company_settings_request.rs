use serde::Deserialize;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCompanySettingsRequest {
    pub units_enabled: Option<bool>,
    pub sell_by_lot_enabled: Option<bool>,
}
