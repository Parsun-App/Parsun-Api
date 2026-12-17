#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreateCreditNoteRequest {
    pub amount: Option<f64>,
    pub reason: Option<String>,
}
