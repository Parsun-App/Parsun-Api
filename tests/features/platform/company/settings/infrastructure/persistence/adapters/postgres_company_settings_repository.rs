use app::features::platform::company::domain::entity::company::INSTALLATION_ID;
use app::features::platform::company::settings::domain::repository::company_settings_repository::CompanySettingsRepository;
use app::features::platform::company::settings::infrastructure::persistence::adapters::postgres_company_settings_repository::PostgresCompanySettingsRepository;
use laravel::testing::prelude::*;

#[laravel::test]
async fn defaults_when_missing_and_round_trips_saved_settings(app: Application) {
    let repository = PostgresCompanySettingsRepository::new();

    let defaults = repository.get().await.expect("defaults");
    assert_eq!(defaults.company_id, INSTALLATION_ID);
    assert!(defaults.units_enabled);
    assert!(defaults.sell_by_lot_enabled);

    let mut settings = defaults.clone();
    settings.update(false, true);
    repository.save(&settings).await.expect("saved");

    let loaded = repository.get().await.expect("loaded");
    assert!(!loaded.units_enabled);
    assert!(loaded.sell_by_lot_enabled);
    app.assert_database_has(
        "company_settings",
        json!({
            "company_id": INSTALLATION_ID.to_string(),
            "units_enabled": false,
            "sell_by_lot_enabled": true
        }),
    )
    .await;

    settings.update(true, false);
    repository.save(&settings).await.expect("updated");
    let reloaded = repository.get().await.expect("reloaded");
    assert!(reloaded.units_enabled);
    assert!(!reloaded.sell_by_lot_enabled);
}
