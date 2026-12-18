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
use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: AuditError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            AuditError::Validation(format!("Invalid audit event id: {raw}")),
        )
    })
}
