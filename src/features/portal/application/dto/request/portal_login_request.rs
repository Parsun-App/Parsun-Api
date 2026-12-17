#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct PortalLoginRequest {
    pub rif: Option<String>,
    pub password: Option<String>,
}
