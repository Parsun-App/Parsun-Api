#[laravel::input]
#[validate(anyone)]
pub struct UpdatePriceTypeRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub active: Option<bool>,
}
