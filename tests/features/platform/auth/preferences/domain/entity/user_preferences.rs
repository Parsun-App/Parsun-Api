use app::features::platform::auth::preferences::domain::entity::user_preferences::UserPreferences;

#[test]
fn defaults_match_expected_ui_settings() {
    let defaults = UserPreferences::defaults();

    assert_eq!(defaults.theme_mode, "system");
    assert_eq!(defaults.color_mode, "minimal");
    assert!(!defaults.shortcuts_enabled);
    assert!(defaults.show_shortcut_hints);
    assert_eq!(defaults.language, "es");
}

#[test]
fn new_validates_theme_color_and_language() {
    let preferences = UserPreferences::new("dark", "informative", true, false, Some("en")).expect("valid");
    assert_eq!(preferences.theme_mode, "dark");
    assert_eq!(preferences.color_mode, "informative");
    assert!(preferences.shortcuts_enabled);
    assert!(!preferences.show_shortcut_hints);
    assert_eq!(preferences.language, "en");

    assert!(UserPreferences::new("neon", "minimal", false, true, None).is_err());
    assert!(UserPreferences::new("light", "rainbow", false, true, None).is_err());
    assert!(UserPreferences::new("light", "minimal", false, true, Some("fr")).is_err());
}

#[test]
fn with_language_changes_only_language() {
    let preferences = UserPreferences::new("light", "informative", true, false, Some("es")).expect("valid");
    let updated = preferences.with_language("en").expect("updated");

    assert_eq!(updated.language, "en");
    assert_eq!(updated.theme_mode, "light");
    assert_eq!(updated.color_mode, "informative");
    assert!(updated.shortcuts_enabled);
    assert!(!updated.show_shortcut_hints);
    assert!(preferences.with_language("de").is_err());
}
