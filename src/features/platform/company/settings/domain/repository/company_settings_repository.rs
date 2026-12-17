use crate::features::platform::company::settings::domain::entity::company_settings::CompanySettings;

#[allow(async_fn_in_trait)]
pub trait CompanySettingsRepository {
    async fn get(&self) -> laravel::Result<CompanySettings>;
    async fn save(&self, settings: &CompanySettings) -> laravel::Result<()>;
}
