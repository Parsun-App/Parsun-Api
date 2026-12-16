#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CancelQuoteRequest {
    pub reason: Option<String>,
}
