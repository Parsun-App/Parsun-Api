#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateWarehouseRequest {
    pub name: Option<String>,
    pub address: Option<String>,
    pub state: Option<String>,
    pub municipality: Option<String>,
    pub postal_code: Option<String>,
    pub active: Option<bool>,
}
