use app::features::platform::company::units::domain::repository::company_unit_settings_repository::CompanyUnitSettingsRepository;
use app::features::platform::company::units::domain::valueobjects::unit_of_measure::UnitOfMeasure;
use app::features::platform::company::units::domain::valueobjects::unit_preset::UnitPreset;
use app::features::platform::company::units::infrastructure::persistence::adapters::postgres_company_unit_settings_repository::PostgresCompanyUnitSettingsRepository;
use laravel::testing::prelude::*;

#[laravel::test]
async fn returns_retail_defaults_when_no_settings_exist(app: Application) {
    let repository = PostgresCompanyUnitSettingsRepository::new();
    app.assert_database_empty("company_unit_settings").await;

    let settings = repository.get().await.expect("settings");
    assert_eq!(settings.preset.code, "RETAIL");
    let codes: Vec<&str> = settings.enabled_units.iter().map(|unit| unit.code).collect();
    assert!(codes.contains(&"UNIT"));
    assert!(codes.contains(&"KG"));
}

#[laravel::test]
async fn saves_and_reloads_custom_units(app: Application) {
    let repository = PostgresCompanyUnitSettingsRepository::new();
    let mut settings = repository.get().await.expect("defaults");
    let construction = UnitPreset::from_code("CONSTRUCTION").expect("preset");
    let m2 = UnitOfMeasure::from_code("M2").expect("m2");
    let kg = UnitOfMeasure::from_code("KG").expect("kg");
    settings.update(construction, vec![kg, m2]);

    repository.save(&settings).await.expect("saved");

    let loaded = repository.get().await.expect("loaded");
    assert_eq!(loaded.preset.code, "CONSTRUCTION");
    assert_eq!(
        loaded.enabled_units.iter().map(|unit| unit.code).collect::<Vec<_>>(),
        vec!["UNIT", "M2", "KG"]
    );
    app.assert_database_count("company_unit_settings", 3).await;

    let mut updated = loaded;
    updated.update(UnitPreset::from_code("CUSTOM").expect("custom"), Vec::new());
    repository.save(&updated).await.expect("updated");
    let reloaded = repository.get().await.expect("reloaded");
    assert_eq!(reloaded.preset.code, "CUSTOM");
    assert_eq!(
        reloaded.enabled_units.iter().map(|u| u.code).collect::<Vec<_>>(),
        vec!["UNIT"]
    );
    app.assert_database_count("company_unit_settings", 1).await;
}
