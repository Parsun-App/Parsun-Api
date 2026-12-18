use crate::features::platform::company::settings::application::dto::response::company_settings_response::CompanySettingsResponse;
use crate::features::platform::company::settings::application::update::request::update_company_settings_request::UpdateCompanySettingsRequest;
use crate::features::platform::company::settings::domain::repository::company_settings_repository::CompanySettingsRepository;

pub async fn execute<R: CompanySettingsRepository>(
    repository: &R,
    request: UpdateCompanySettingsRequest,
) -> laravel::Result<CompanySettingsResponse> {
    let units_enabled = request
        .units_enabled
        .ok_or_else(|| crate::shared::infrastructure::i18n::http_error(400, "Units enabled flag is required"))?;
    let sell_by_lot_enabled = request
        .sell_by_lot_enabled
        .ok_or_else(|| crate::shared::infrastructure::i18n::http_error(400, "Sell by lot enabled flag is required"))?;
    let mut settings = repository.get().await?;
    settings.update(units_enabled, sell_by_lot_enabled);
    repository.save(&settings).await?;
    let saved = repository.get().await?;
    Ok(CompanySettingsResponse {
        units_enabled: saved.units_enabled,
        sell_by_lot_enabled: saved.sell_by_lot_enabled,
    })
}
