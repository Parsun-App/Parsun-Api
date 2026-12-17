use std::sync::{Arc, Mutex};

use app::features::platform::company::domain::entity::company::INSTALLATION_ID;
use app::features::platform::company::units::application::update::request::update_company_units_request::UpdateCompanyUnitsRequest;
use app::features::platform::company::units::application::update::use_case::update_company_units_use_case;
use app::features::platform::company::units::domain::entity::company_unit_settings::CompanyUnitSettings;
use app::features::platform::company::units::domain::repository::company_unit_settings_repository::CompanyUnitSettingsRepository;

#[derive(Clone)]
struct FakeUnitSettingsRepository {
    settings: Arc<Mutex<CompanyUnitSettings>>,
    save_count: Arc<Mutex<usize>>,
}

impl FakeUnitSettingsRepository {
    fn new() -> Self {
        Self {
            settings: Arc::new(Mutex::new(CompanyUnitSettings::defaults(INSTALLATION_ID))),
            save_count: Arc::new(Mutex::new(0)),
        }
    }
}

impl CompanyUnitSettingsRepository for FakeUnitSettingsRepository {
    async fn get(&self) -> laravel::Result<CompanyUnitSettings> {
        Ok(self.settings.lock().expect("lock").clone())
    }

    async fn save(&self, settings: &CompanyUnitSettings) -> laravel::Result<()> {
        *self.settings.lock().expect("lock") = settings.clone();
        *self.save_count.lock().expect("lock") += 1;
        Ok(())
    }
}

#[tokio::test]
async fn saves_selected_units_and_returns_sorted_result() {
    let repository = FakeUnitSettingsRepository::new();

    let response = update_company_units_use_case::execute(
        &repository,
        UpdateCompanyUnitsRequest {
            preset: Some("CONSTRUCTION".to_owned()),
            units: Some(vec!["M2".to_owned(), "KG".to_owned()]),
        },
    )
    .await
    .expect("updated");

    assert_eq!(response.preset, "CONSTRUCTION");
    assert_eq!(response.enabled_units, vec!["UNIT", "M2", "KG"]);
    assert_eq!(*repository.save_count.lock().expect("lock"), 1);
}

#[tokio::test]
async fn empty_units_uses_preset_recommendations() {
    let repository = FakeUnitSettingsRepository::new();

    let response = update_company_units_use_case::execute(
        &repository,
        UpdateCompanyUnitsRequest {
            preset: Some("CUSTOM".to_owned()),
            units: None,
        },
    )
    .await
    .expect("updated");

    assert_eq!(response.preset, "CUSTOM");
    assert_eq!(response.enabled_units, vec!["UNIT"]);
}

#[tokio::test]
async fn rejects_invalid_preset_unit_and_excess_selection() {
    let repository = FakeUnitSettingsRepository::new();

    let error = update_company_units_use_case::execute(
        &repository,
        UpdateCompanyUnitsRequest {
            preset: None,
            units: Some(vec!["UNIT".to_owned()]),
        },
    )
    .await
    .expect_err("missing preset");
    assert_eq!(error.status().as_u16(), 400);

    let error = update_company_units_use_case::execute(
        &repository,
        UpdateCompanyUnitsRequest {
            preset: Some("UNKNOWN".to_owned()),
            units: None,
        },
    )
    .await
    .expect_err("unknown preset");
    assert_eq!(error.status().as_u16(), 400);

    let error = update_company_units_use_case::execute(
        &repository,
        UpdateCompanyUnitsRequest {
            preset: Some("RETAIL".to_owned()),
            units: Some(vec!["PARSEC".to_owned()]),
        },
    )
    .await
    .expect_err("unknown unit");
    assert_eq!(error.status().as_u16(), 400);

    let error = update_company_units_use_case::execute(
        &repository,
        UpdateCompanyUnitsRequest {
            preset: Some("RETAIL".to_owned()),
            units: Some(vec!["UNIT".to_owned(); 41]),
        },
    )
    .await
    .expect_err("too many units");
    assert_eq!(error.status().as_u16(), 400);

    assert_eq!(*repository.save_count.lock().expect("lock"), 0);
}
