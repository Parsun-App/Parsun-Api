use laravel::db;
use uuid::Uuid;

use crate::features::platform::company::domain::entity::company::INSTALLATION_ID;
use crate::features::platform::company::units::domain::entity::company_unit_settings::CompanyUnitSettings;
use crate::features::platform::company::units::domain::repository::company_unit_settings_repository::CompanyUnitSettingsRepository;
use crate::features::platform::company::units::domain::valueobjects::unit_of_measure::{self, UnitOfMeasure};
use crate::features::platform::company::units::domain::valueobjects::unit_preset::{self, UnitPreset};

#[derive(Debug, db::FromRow)]
struct UnitSettingRow {
    preset: String,
    unit_code: String,
    enabled: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PostgresCompanyUnitSettingsRepository;

impl PostgresCompanyUnitSettingsRepository {
    pub fn new() -> Self { Self }
}

impl CompanyUnitSettingsRepository for PostgresCompanyUnitSettingsRepository {
    async fn get(&self) -> laravel::Result<CompanyUnitSettings> {
        let company_id = INSTALLATION_ID;
        let rows: Vec<UnitSettingRow> = db::query!(
            "SELECT preset, unit_code, enabled
             FROM company_unit_settings WHERE company_id = {company_id}
             ORDER BY sort_order ASC"
        )
        .select_as()
        .await?;
        if rows.is_empty() {
            return Ok(CompanyUnitSettings::defaults(company_id));
        }
        let preset = UnitPreset::from_or_none(&rows[0].preset).unwrap_or_else(|| {
            unit_preset::ALL
                .iter()
                .find(|preset| preset.code == "CUSTOM")
                .unwrap_or(&unit_preset::ALL[0])
        });
        let units: Vec<&'static UnitOfMeasure> = rows
            .iter()
            .filter(|row| row.enabled)
            .filter_map(|row| UnitOfMeasure::from_or_none(&row.unit_code))
            .collect();
        Ok(CompanyUnitSettings::reconstitute(company_id, preset, units))
    }

    async fn save(&self, settings: &CompanyUnitSettings) -> laravel::Result<()> {
        let company_id = settings.company_id;
        db::query!(
            "DELETE FROM company_unit_settings WHERE company_id = {company_id}"
        )
        .delete()
        .await?;
        let mut units = settings.enabled_units.clone();
        units.sort_by_key(|unit| unit.ordinal());
        for unit in units {
            let id = Uuid::new_v4();
            let preset = settings.preset.code.to_owned();
            let unit_code = unit.code.to_owned();
            let sort_order = unit.ordinal() as i32;
            db::query!(
                "INSERT INTO company_unit_settings
                    (id, company_id, preset, unit_code, enabled, sort_order)
                 VALUES ({id}, {company_id}, {preset}, {unit_code}, true, {sort_order})"
            )
            .insert()
            .await?;
        }
        let _ = unit_of_measure::ALL;
        Ok(())
    }
}
