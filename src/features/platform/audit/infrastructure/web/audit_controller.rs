use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::platform::audit::application::dto::request::audit_list_query::{
    AuditFilterOptionsQuery, AuditListQuery,
};
use crate::features::platform::audit::application::dto::response::audit_event_response::AuditEventResponse;
use crate::features::platform::audit::application::dto::response::audit_filter_options_response::AuditFilterOptionsResponse;
use crate::features::platform::audit::application::exceptions::AuditError;
use crate::features::platform::audit::application::get_events::use_case::get_audit_events_use_case as use_case;
use crate::features::platform::audit::infrastructure::persistence::queries::audit_queries::AuditQueries;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

fn to_http(error: AuditError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, AuditError::Validation(format!("Invalid audit event id: {raw}")))
    })
}

pub async fn find(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<AuditListQuery>,
) -> laravel::Result<Json<PageResponse<AuditEventResponse>>> {
    let filter = use_case::filter_from_query(query).map_err(to_http)?;
    let response = use_case::find(&AuditQueries::new(), filter)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn filter_options(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<AuditFilterOptionsQuery>,
) -> laravel::Result<Json<AuditFilterOptionsResponse>> {
    let entity_type = use_case::parse_entity_type_filter(query.entity_type.as_deref()).map_err(to_http)?;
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
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<AuditEventResponse>> {
    let id = parse_id(id)?;
    let response = use_case::get(&AuditQueries::new(), id)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}
