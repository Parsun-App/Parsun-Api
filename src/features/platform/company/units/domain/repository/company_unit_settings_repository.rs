use crate::features::platform::company::units::domain::entity::company_unit_settings::CompanyUnitSettings;

#[allow(async_fn_in_trait)]
pub trait CompanyUnitSettingsRepository {
    async fn get(&self) -> laravel::Result<CompanyUnitSettings>;
    async fn save(&self, settings: &CompanyUnitSettings) -> laravel::Result<()>;
}
