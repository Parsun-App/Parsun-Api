use app::features::platform::company::domain::entity::company::INSTALLATION_ID;
use app::features::platform::company::units::domain::entity::company_unit_settings::{CompanyUnitSettings, normalize};
use app::features::platform::company::units::domain::valueobjects::unit_of_measure::UnitOfMeasure;
use app::features::platform::company::units::domain::valueobjects::unit_preset::UnitPreset;

#[test]
fn defaults_use_retail_preset_and_recommended_units() {
    let settings = CompanyUnitSettings::defaults(INSTALLATION_ID);
    assert_eq!(settings.company_id, INSTALLATION_ID);
    assert_eq!(settings.preset.code, "RETAIL");
    let codes: Vec<&str> = settings.enabled_units.iter().map(|unit| unit.code).collect();
    assert!(codes.contains(&"UNIT"));
    assert!(codes.contains(&"KG"));
    assert_eq!(codes.first(), Some(&"UNIT"));
}

#[test]
fn normalize_deduplicates_and_ensures_unit_is_present() {
    let kg = UnitOfMeasure::from_code("KG").expect("kg");
    let unit = UnitOfMeasure::from_code("UNIT").expect("unit");
    let normalized = normalize(vec![kg, kg]);
    let codes: Vec<&str> = normalized.iter().map(|unit| unit.code).collect();
    assert_eq!(codes, vec!["KG", "UNIT"]);

    let normalized = normalize(vec![unit, kg, unit]);
    let codes: Vec<&str> = normalized.iter().map(|unit| unit.code).collect();
    assert_eq!(codes, vec!["UNIT", "KG"]);
}

#[test]
fn update_with_empty_units_falls_back_to_preset_recommendations() {
    let mut settings = CompanyUnitSettings::defaults(INSTALLATION_ID);
    let construction = UnitPreset::from_code("CONSTRUCTION").expect("preset");
    settings.update(construction, Vec::new());
    assert_eq!(settings.preset.code, "CONSTRUCTION");
    let codes: Vec<&str> = settings.enabled_units.iter().map(|unit| unit.code).collect();
    assert_eq!(
        codes,
        construction
            .recommended_units()
            .iter()
            .map(|u| u.code)
            .collect::<Vec<_>>()
    );
}

#[test]
fn update_with_explicit_units_uses_them_and_adds_unit() {
    let mut settings = CompanyUnitSettings::defaults(INSTALLATION_ID);
    let custom = UnitPreset::from_code("CUSTOM").expect("preset");
    let m2 = UnitOfMeasure::from_code("M2").expect("m2");
    let kg = UnitOfMeasure::from_code("KG").expect("kg");
    settings.update(custom, vec![m2, kg, m2]);
    let codes: Vec<&str> = settings.enabled_units.iter().map(|unit| unit.code).collect();
    assert_eq!(codes, vec!["M2", "KG", "UNIT"]);
}
