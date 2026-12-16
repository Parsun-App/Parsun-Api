#[laravel::input]
#[serde(rename_all = "camelCase")]
pub struct AddressRequest {
    pub address: Option<String>,
    pub billing: Option<bool>,
    pub active: Option<bool>,
}
