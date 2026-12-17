use serde::Deserialize;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
pub struct UpdateCompanyUnitsRequest {
    pub preset: Option<String>,
    pub units: Option<Vec<String>>,
}
