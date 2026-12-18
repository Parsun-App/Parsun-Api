use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;
use crate::features::platform::company::settings::application::dto::response::company_settings_response::CompanySettingsResponse;
use crate::features::platform::company::settings::application::get::use_case::get_company_settings_use_case;
use crate::features::platform::company::settings::application::update::request::update_company_settings_request::UpdateCompanySettingsRequest;
use crate::features::platform::company::settings::application::update::use_case::update_company_settings_use_case;
use crate::features::platform::company::settings::infrastructure::persistence::adapters::postgres_company_settings_repository::PostgresCompanySettingsRepository;
use crate::shared::infrastructure::security::JwtUser;

pub(crate) fn repository() -> PostgresCompanySettingsRepository {
    PostgresCompanySettingsRepository::new()
}
