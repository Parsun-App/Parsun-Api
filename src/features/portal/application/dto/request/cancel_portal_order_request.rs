#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CancelPortalOrderRequest {
    pub reason: Option<String>,
}
