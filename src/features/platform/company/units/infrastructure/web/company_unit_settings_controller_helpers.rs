use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;
use crate::features::platform::company::units::application::dto::response::company_units_response::CompanyUnitsResponse;
use crate::features::platform::company::units::application::dto::response::unit_preset_response::UnitPresetResponse;
use crate::features::platform::company::units::application::get::use_case::get_company_units_use_case;
use crate::features::platform::company::units::application::update::request::update_company_units_request::UpdateCompanyUnitsRequest;
use crate::features::platform::company::units::application::update::use_case::update_company_units_use_case;
use crate::features::platform::company::units::infrastructure::persistence::adapters::postgres_company_unit_settings_repository::PostgresCompanyUnitSettingsRepository;
use crate::shared::infrastructure::security::JwtUser;

pub(crate) fn repository() -> PostgresCompanyUnitSettingsRepository {
    PostgresCompanyUnitSettingsRepository::new()
}
