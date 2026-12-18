use crate::features::platform::company::units::application::dto::response::company_units_response::{
    CompanyUnitsResponse, UnitOption,
};
use crate::features::platform::company::units::application::dto::response::unit_preset_response::UnitPresetResponse;
use crate::features::platform::company::units::domain::repository::company_unit_settings_repository::CompanyUnitSettingsRepository;
use crate::features::platform::company::units::domain::valueobjects::unit_of_measure::ALL as ALL_UNITS;
use crate::features::platform::company::units::domain::valueobjects::unit_preset::ALL as ALL_PRESETS;

pub async fn get<R: CompanyUnitSettingsRepository>(repository: &R) -> laravel::Result<CompanyUnitsResponse> {
    let settings = repository.get().await?;
    let available = ALL_UNITS
        .iter()
        .map(|unit| UnitOption {
            code: unit.code.to_owned(),
            label: unit.label.to_owned(),
            symbol: unit.symbol.to_owned(),
            kind: unit.kind.to_owned(),
            allows_decimals: unit.allows_decimals,
        })
        .collect();
    let mut enabled: Vec<
        &crate::features::platform::company::units::domain::valueobjects::unit_of_measure::UnitOfMeasure,
    > = settings.enabled_units.clone();
    enabled.sort_by_key(|unit| unit.ordinal());
    Ok(CompanyUnitsResponse {
        preset: settings.preset.code.to_owned(),
        enabled_units: enabled.into_iter().map(|unit| unit.code.to_owned()).collect(),
        available_units: available,
    })
}

pub fn presets() -> Vec<UnitPresetResponse> {
    ALL_PRESETS
        .iter()
        .map(|preset| UnitPresetResponse {
            code: preset.code.to_owned(),
            label: preset.label.to_owned(),
            units: preset.recommended.iter().map(|code| (*code).to_owned()).collect(),
        })
        .collect()
}
