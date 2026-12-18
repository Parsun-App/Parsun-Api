use laravel::db;

use crate::features::platform::company::domain::entity::company::INSTALLATION_ID;
use crate::features::platform::company::settings::domain::entity::company_settings::CompanySettings;
use crate::features::platform::company::settings::domain::repository::company_settings_repository::CompanySettingsRepository;

#[derive(Debug, db::FromRow)]
struct SettingsRow {
    units_enabled: bool,
    sell_by_lot_enabled: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PostgresCompanySettingsRepository;

impl PostgresCompanySettingsRepository {
    pub fn new() -> Self {
        Self
    }
}

impl CompanySettingsRepository for PostgresCompanySettingsRepository {
    async fn get(&self) -> laravel::Result<CompanySettings> {
        let company_id = INSTALLATION_ID;
        let row: Option<SettingsRow> = db::query!(
            "SELECT units_enabled, sell_by_lot_enabled
             FROM company_settings WHERE company_id = {company_id}"
        )
        .select_one_as()
        .await?;
        Ok(row
            .map(|row| CompanySettings::reconstitute(company_id, row.units_enabled, row.sell_by_lot_enabled))
            .unwrap_or_else(|| CompanySettings::defaults(company_id)))
    }

    async fn save(&self, settings: &CompanySettings) -> laravel::Result<()> {
        let company_id = settings.company_id;
        let units_enabled = settings.units_enabled;
        let sell_by_lot_enabled = settings.sell_by_lot_enabled;
        db::query!(
            "INSERT INTO company_settings (company_id, units_enabled, sell_by_lot_enabled, updated_at)
             VALUES ({company_id}, {units_enabled}, {sell_by_lot_enabled}, CURRENT_TIMESTAMP)
             ON CONFLICT (company_id) DO UPDATE SET
                units_enabled = EXCLUDED.units_enabled,
                sell_by_lot_enabled = EXCLUDED.sell_by_lot_enabled,
                updated_at = CURRENT_TIMESTAMP"
        )
        .insert()
        .await?;
        Ok(())
    }
}
