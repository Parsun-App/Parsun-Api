use app::features::platform::company::units::domain::valueobjects::unit_preset::{self, UnitPreset};

#[test]
fn parses_presets_case_insensitively() {
    let preset = UnitPreset::from_code(" retail ").expect("preset");
    assert_eq!(preset.code, "RETAIL");
    assert_eq!(UnitPreset::from_or_none("food").map(|p| p.code), Some("FOOD"));
    assert!(UnitPreset::from_or_none("").is_none());
}

#[test]
fn rejects_blank_and_unknown_presets() {
    assert!(UnitPreset::from_code("").expect_err("blank").contains("required"));
    assert!(
        UnitPreset::from_code("UNKNOWN")
            .expect_err("unknown")
            .contains("Unknown unit preset")
    );
}

#[test]
fn recommended_units_resolve_to_known_units_and_include_unit() {
    let mut codes: Vec<&str> = unit_preset::ALL.iter().map(|preset| preset.code).collect();
    let total = codes.len();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), total);

    for preset in unit_preset::ALL {
        let recommended = preset.recommended_units();
        assert_eq!(recommended.len(), preset.recommended.len());
    }
    let retail = UnitPreset::from_code("RETAIL").expect("retail");
    assert!(retail.recommended_units().iter().any(|unit| unit.code == "UNIT"));
}
