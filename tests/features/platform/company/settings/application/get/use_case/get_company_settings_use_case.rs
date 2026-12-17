use std::sync::{Arc, Mutex};

use app::features::platform::company::domain::entity::company::INSTALLATION_ID;
use app::features::platform::company::settings::application::get::use_case::get_company_settings_use_case;
use app::features::platform::company::settings::domain::entity::company_settings::CompanySettings;
use app::features::platform::company::settings::domain::repository::company_settings_repository::CompanySettingsRepository;

#[derive(Clone)]
struct FakeSettingsRepository {
    settings: Arc<Mutex<CompanySettings>>,
}

impl CompanySettingsRepository for FakeSettingsRepository {
    async fn get(&self) -> laravel::Result<CompanySettings> {
        Ok(self.settings.lock().expect("lock").clone())
    }

    async fn save(&self, settings: &CompanySettings) -> laravel::Result<()> {
        *self.settings.lock().expect("lock") = settings.clone();
        Ok(())
    }
}

#[tokio::test]
async fn get_maps_repository_settings() {
    let repository = FakeSettingsRepository {
        settings: Arc::new(Mutex::new(CompanySettings::reconstitute(INSTALLATION_ID, false, true))),
    };

    let response = get_company_settings_use_case::get(&repository).await.expect("settings");
    assert!(!response.units_enabled);
    assert!(response.sell_by_lot_enabled);
}
