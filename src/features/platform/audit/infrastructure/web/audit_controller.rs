use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::platform::audit::application::dto::response::audit_event_response::AuditEventResponse;
use crate::features::platform::audit::application::dto::response::audit_filter_options_response::AuditFilterOptionsResponse;
use crate::features::platform::audit::application::exceptions::AuditError;
use crate::features::platform::audit::application::get_events::use_case::get_audit_events_use_case as use_case;
use crate::features::platform::audit::domain::valueobjects::audit_action;
use crate::features::platform::audit::domain::valueobjects::audit_entity_type;
use crate::features::platform::audit::domain::valueobjects::audit_filter::AuditFilter;
use crate::features::platform::audit::infrastructure::persistence::queries::audit_queries::AuditQueries;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

const MAX_PAGE_SIZE: i64 = 100;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct AuditListQuery {
    pub entity_type: Option<String>,
    pub entity_id: Option<Uuid>,
    pub module: Option<String>,
    pub action: Option<Vec<String>>,
    pub actor_id: Option<Uuid>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct AuditFilterOptionsQuery {
    pub entity_type: Option<String>,
    pub entity_id: Option<Uuid>,
    pub module: Option<String>,
}

fn to_http(error: AuditError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, AuditError::Validation(format!("Invalid audit event id: {raw}")))
    })
}

fn parse_entity_type(value: Option<&str>) -> laravel::Result<Option<String>> {
    audit_entity_type::parse(value).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, AuditError::Validation("audit.errors.unknownEntityType".into()))
    })
}

fn parse_actions(values: Option<Vec<String>>) -> laravel::Result<Vec<String>> {
    let Some(values) = values else { return Ok(Vec::new()); };
    let mut result = Vec::new();
    for value in values {
        let parsed = audit_action::parse(&value)
            .map_err(|_| crate::shared::infrastructure::i18n::http_error(400, AuditError::Validation("audit.errors.unknownAction".into())))?;
        if !result.contains(&parsed) {
            result.push(parsed);
        }
    }
    Ok(result)
}

pub async fn find(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<AuditListQuery>,
) -> laravel::Result<Json<PageResponse<AuditEventResponse>>> {
    crate::features::platform::auth::authorization::application::services::access_service::require_permission(
        user.id, "AUDIT_TRAIL", "VIEW_LIST",
    )
    .await
    .map_err(|error| crate::shared::infrastructure::i18n::http_error(error.status(), error))?;
    let size = query.size.unwrap_or(20);
    if size > MAX_PAGE_SIZE {
        return Err(crate::shared::infrastructure::i18n::http_error(
            400,
            AuditError::Validation("audit.errors.invalidPageSize".into()),
        ));
    }
    let filter = AuditFilter {
        entity_type: parse_entity_type(query.entity_type.as_deref())?,
        entity_id: query.entity_id,
        module: query.module,
        actions: parse_actions(query.action)?,
        actor_id: query.actor_id,
        from: query.from,
        to: query.to,
        page: query.page.unwrap_or(0),
        size,
    };
    let response = use_case::find(&AuditQueries::new(), filter)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn filter_options(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<AuditFilterOptionsQuery>,
) -> laravel::Result<Json<AuditFilterOptionsResponse>> {
    crate::features::platform::auth::authorization::application::services::access_service::require_permission(
        user.id, "AUDIT_TRAIL", "VIEW_LIST",
    )
    .await
    .map_err(|error| crate::shared::infrastructure::i18n::http_error(error.status(), error))?;
    let entity_type = parse_entity_type(query.entity_type.as_deref())?;
    let response = use_case::filter_options(
        &AuditQueries::new(),
        entity_type.as_deref(),
        query.entity_id,
        query.module.as_deref(),
    )
    .await
    .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<AuditEventResponse>> {
    crate::features::platform::auth::authorization::application::services::access_service::require_permission(
        user.id, "AUDIT_TRAIL", "VIEW_LIST",
    )
    .await
    .map_err(|error| crate::shared::infrastructure::i18n::http_error(error.status(), error))?;
    let id = parse_id(id)?;
    let response = use_case::get(&AuditQueries::new(), id)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}
