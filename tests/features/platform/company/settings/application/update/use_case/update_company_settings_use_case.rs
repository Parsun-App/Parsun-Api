use std::sync::{Arc, Mutex};

use app::features::platform::company::domain::entity::company::INSTALLATION_ID;
use app::features::platform::company::settings::application::update::request::update_company_settings_request::UpdateCompanySettingsRequest;
use app::features::platform::company::settings::application::update::use_case::update_company_settings_use_case;
use app::features::platform::company::settings::domain::entity::company_settings::CompanySettings;
use app::features::platform::company::settings::domain::repository::company_settings_repository::CompanySettingsRepository;

#[derive(Clone)]
struct FakeSettingsRepository {
    settings: Arc<Mutex<CompanySettings>>,
    saved: Arc<Mutex<Vec<(bool, bool)>>>,
}

impl FakeSettingsRepository {
    fn new() -> Self {
        Self {
            settings: Arc::new(Mutex::new(CompanySettings::defaults(INSTALLATION_ID))),
            saved: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl CompanySettingsRepository for FakeSettingsRepository {
    async fn get(&self) -> laravel::Result<CompanySettings> {
        Ok(self.settings.lock().expect("lock").clone())
    }

    async fn save(&self, settings: &CompanySettings) -> laravel::Result<()> {
        *self.settings.lock().expect("lock") = settings.clone();
        self.saved
            .lock()
            .expect("lock")
            .push((settings.units_enabled, settings.sell_by_lot_enabled));
        Ok(())
    }
}

#[tokio::test]
async fn saves_flags_and_returns_them() {
    let repository = FakeSettingsRepository::new();

    let response = update_company_settings_use_case::execute(
        &repository,
        UpdateCompanySettingsRequest {
            units_enabled: Some(false),
            sell_by_lot_enabled: Some(false),
        },
    )
    .await
    .expect("updated");

    assert!(!response.units_enabled);
    assert!(!response.sell_by_lot_enabled);
    assert_eq!(repository.saved.lock().expect("lock").as_slice(), &[(false, false)]);
}

#[tokio::test]
async fn requires_both_flags() {
    let repository = FakeSettingsRepository::new();

    let missing_units = update_company_settings_use_case::execute(
        &repository,
        UpdateCompanySettingsRequest {
            units_enabled: None,
            sell_by_lot_enabled: Some(true),
        },
    )
    .await
    .expect_err("units required");
    assert_eq!(missing_units.status().as_u16(), 400);

    let missing_lot = update_company_settings_use_case::execute(
        &repository,
        UpdateCompanySettingsRequest {
            units_enabled: Some(true),
            sell_by_lot_enabled: None,
        },
    )
    .await
    .expect_err("lot required");
    assert_eq!(missing_lot.status().as_u16(), 400);
    assert!(repository.saved.lock().expect("lock").is_empty());
}
