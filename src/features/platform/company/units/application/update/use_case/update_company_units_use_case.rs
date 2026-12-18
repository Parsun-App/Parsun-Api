use crate::features::platform::company::units::application::dto::response::company_units_response::CompanyUnitsResponse;
use crate::features::platform::company::units::application::get::use_case::get_company_units_use_case;
use crate::features::platform::company::units::application::update::request::update_company_units_request::UpdateCompanyUnitsRequest;
use crate::features::platform::company::units::domain::repository::company_unit_settings_repository::CompanyUnitSettingsRepository;
use crate::features::platform::company::units::domain::valueobjects::unit_of_measure::UnitOfMeasure;
use crate::features::platform::company::units::domain::valueobjects::unit_preset::UnitPreset;

pub async fn execute<R: CompanyUnitSettingsRepository>(
    repository: &R,
    request: UpdateCompanyUnitsRequest,
) -> laravel::Result<CompanyUnitsResponse> {
    let preset = UnitPreset::from_code(request.preset.as_deref().unwrap_or(""))
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(400, error))?;
    let values = request.units.unwrap_or_default();
    if values.len() > 40 {
        return Err(crate::shared::infrastructure::i18n::http_error(
            400,
            "Too many units selected",
        ));
    }
    let mut units = Vec::new();
    for value in values {
        let unit = UnitOfMeasure::from_code(&value)
            .map_err(|error| crate::shared::infrastructure::i18n::http_error(400, error))?;
        units.push(unit);
    }
    let mut settings = repository.get().await?;
    settings.update(preset, units);
    repository.save(&settings).await?;
    get_company_units_use_case::get(repository).await
}
