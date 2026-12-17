use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;

use crate::features::platform::auth::authorization::application::exceptions::AccessError;
use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::company::units::application::dto::response::company_units_response::CompanyUnitsResponse;
use crate::features::platform::company::units::application::dto::response::unit_preset_response::UnitPresetResponse;
use crate::features::platform::company::units::application::get::use_case::get_company_units_use_case;
use crate::features::platform::company::units::application::update::request::update_company_units_request::UpdateCompanyUnitsRequest;
use crate::features::platform::company::units::application::update::use_case::update_company_units_use_case;
use crate::features::platform::company::units::infrastructure::persistence::adapters::postgres_company_unit_settings_repository::PostgresCompanyUnitSettingsRepository;
use crate::shared::infrastructure::security::JwtUser;

fn repository() -> PostgresCompanyUnitSettingsRepository { PostgresCompanyUnitSettingsRepository::new() }

async fn require(user_id: uuid::Uuid, action: &str) -> laravel::Result<()> {
    access_service::require_permission(user_id, "COMPANY", action)
        .await
        .map_err(|error: AccessError| crate::shared::infrastructure::i18n::http_error(error.status(), error))?;
    Ok(())
}

pub async fn get(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<CompanyUnitsResponse>> {
    require(user.id, "VIEW").await?;
    Ok(Json(get_company_units_use_case::get(&repository()).await?))
}

pub async fn presets(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<Vec<UnitPresetResponse>>> {
    require(user.id, "VIEW").await?;
    Ok(Json(get_company_units_use_case::presets()))
}

pub async fn update(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<UpdateCompanyUnitsRequest>,
) -> laravel::Result<Json<CompanyUnitsResponse>> {
    require(user.id, "EDIT").await?;
    Ok(Json(update_company_units_use_case::execute(&repository(), request).await?))
}
