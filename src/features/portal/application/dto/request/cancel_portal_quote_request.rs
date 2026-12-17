#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CancelPortalQuoteRequest {
    pub reason: Option<String>,
}
