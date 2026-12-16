#[laravel::input]
#[serde(rename_all = "camelCase")]
pub struct PhoneRequest {
    pub phone: Option<String>,
}
