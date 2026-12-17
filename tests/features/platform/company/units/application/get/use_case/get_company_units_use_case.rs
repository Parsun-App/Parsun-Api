use std::sync::{Arc, Mutex};

use app::features::platform::company::domain::entity::company::INSTALLATION_ID;
use app::features::platform::company::units::application::get::use_case::get_company_units_use_case;
use app::features::platform::company::units::domain::entity::company_unit_settings::CompanyUnitSettings;
use app::features::platform::company::units::domain::repository::company_unit_settings_repository::CompanyUnitSettingsRepository;
use app::features::platform::company::units::domain::valueobjects::unit_of_measure::UnitOfMeasure;
use app::features::platform::company::units::domain::valueobjects::unit_preset::UnitPreset;

#[derive(Clone)]
struct FakeUnitSettingsRepository {
    settings: Arc<Mutex<CompanyUnitSettings>>,
}

impl CompanyUnitSettingsRepository for FakeUnitSettingsRepository {
    async fn get(&self) -> laravel::Result<CompanyUnitSettings> {
        Ok(self.settings.lock().expect("lock").clone())
    }

    async fn save(&self, settings: &CompanyUnitSettings) -> laravel::Result<()> {
        *self.settings.lock().expect("lock") = settings.clone();
        Ok(())
    }
}

#[tokio::test]
async fn get_sorts_enabled_units_and_lists_available_options() {
    let preset = UnitPreset::from_code("CUSTOM").expect("preset");
    let kg = UnitOfMeasure::from_code("KG").expect("kg");
    let m2 = UnitOfMeasure::from_code("M2").expect("m2");
    let settings = CompanyUnitSettings::reconstitute(INSTALLATION_ID, preset, vec![kg, m2]);
    let repository = FakeUnitSettingsRepository {
        settings: Arc::new(Mutex::new(settings)),
    };

    let response = get_company_units_use_case::get(&repository).await.expect("units");

    assert_eq!(response.preset, "CUSTOM");
    assert_eq!(response.enabled_units, vec!["UNIT", "M2", "KG"]);
    assert_eq!(response.available_units.len(), 32);
    let unit = response
        .available_units
        .iter()
        .find(|unit| unit.code == "UNIT")
        .expect("unit option");
    assert_eq!(unit.symbol, "u");
    assert!(!unit.allows_decimals);
}

#[test]
fn presets_lists_all_presets_with_recommended_codes() {
    let presets = get_company_units_use_case::presets();
    assert_eq!(presets.len(), 10);
    let custom = presets
        .iter()
        .find(|preset| preset.code == "CUSTOM")
        .expect("custom preset");
    assert_eq!(custom.units, vec!["UNIT"]);
    let retail = presets
        .iter()
        .find(|preset| preset.code == "RETAIL")
        .expect("retail preset");
    assert!(retail.units.contains(&"KG".to_owned()));
}
