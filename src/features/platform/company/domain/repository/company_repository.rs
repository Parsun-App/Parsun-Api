use crate::features::platform::company::domain::entity::company::Company;

#[allow(async_fn_in_trait)]
pub trait CompanyRepository {
    async fn find(&self) -> laravel::Result<Company>;
    async fn lock(&self) -> laravel::Result<Company>;
    async fn save(&self, company: &Company) -> laravel::Result<()>;
}
