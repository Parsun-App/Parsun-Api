use crate::features::platform::company::settings::application::dto::response::company_settings_response::CompanySettingsResponse;
use crate::features::platform::company::settings::domain::repository::company_settings_repository::CompanySettingsRepository;

pub async fn get<R: CompanySettingsRepository>(repository: &R) -> laravel::Result<CompanySettingsResponse> {
    let settings = repository.get().await?;
    Ok(CompanySettingsResponse {
        units_enabled: settings.units_enabled,
        sell_by_lot_enabled: settings.sell_by_lot_enabled,
    })
}
