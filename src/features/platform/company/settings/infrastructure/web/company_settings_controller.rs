use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;

use crate::features::platform::auth::authorization::application::exceptions::AccessError;
use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::company::settings::application::dto::response::company_settings_response::CompanySettingsResponse;
use crate::features::platform::company::settings::application::get::use_case::get_company_settings_use_case;
use crate::features::platform::company::settings::application::update::request::update_company_settings_request::UpdateCompanySettingsRequest;
use crate::features::platform::company::settings::application::update::use_case::update_company_settings_use_case;
use crate::features::platform::company::settings::infrastructure::persistence::adapters::postgres_company_settings_repository::PostgresCompanySettingsRepository;
use crate::shared::infrastructure::security::JwtUser;

fn repository() -> PostgresCompanySettingsRepository { PostgresCompanySettingsRepository::new() }

async fn require(user_id: uuid::Uuid, action: &str) -> laravel::Result<()> {
    access_service::require_permission(user_id, "COMPANY", action)
        .await
        .map_err(|error: AccessError| crate::shared::infrastructure::i18n::http_error(error.status(), error))?;
    Ok(())
}

pub async fn get(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<CompanySettingsResponse>> {
    require(user.id, "VIEW").await?;
    Ok(Json(get_company_settings_use_case::get(&repository()).await?))
}

pub async fn update(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<UpdateCompanySettingsRequest>,
) -> laravel::Result<Json<CompanySettingsResponse>> {
    require(user.id, "EDIT").await?;
    Ok(Json(update_company_settings_use_case::execute(&repository(), request).await?))
}
