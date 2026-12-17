#[laravel::input]
#[validate(anyone)]
pub struct CreateCategoryRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}
