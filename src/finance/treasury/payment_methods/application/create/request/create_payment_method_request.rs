#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreatePaymentMethodRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}
