use app::features::platform::company::domain::entity::company::INSTALLATION_ID;
use app::features::platform::company::settings::domain::entity::company_settings::CompanySettings;

#[test]
fn defaults_enable_units_and_sell_by_lot() {
    let settings = CompanySettings::defaults(INSTALLATION_ID);
    assert_eq!(settings.company_id, INSTALLATION_ID);
    assert!(settings.units_enabled);
    assert!(settings.sell_by_lot_enabled);
}

#[test]
fn reconstitute_keeps_stored_flags() {
    let settings = CompanySettings::reconstitute(INSTALLATION_ID, false, true);
    assert!(!settings.units_enabled);
    assert!(settings.sell_by_lot_enabled);
}

#[test]
fn update_replaces_both_flags() {
    let mut settings = CompanySettings::defaults(INSTALLATION_ID);
    settings.update(false, false);
    assert!(!settings.units_enabled);
    assert!(!settings.sell_by_lot_enabled);
    settings.update(true, false);
    assert!(settings.units_enabled);
    assert!(!settings.sell_by_lot_enabled);
}
