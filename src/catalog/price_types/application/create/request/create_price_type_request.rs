#[laravel::input]
#[validate(anyone)]
pub struct CreatePriceTypeRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}
