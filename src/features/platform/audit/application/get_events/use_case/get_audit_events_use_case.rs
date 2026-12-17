use uuid::Uuid;

use crate::features::platform::audit::application::dto::response::audit_event_response::AuditEventResponse;
use crate::features::platform::audit::application::dto::response::audit_filter_options_response::AuditFilterOptionsResponse;
use crate::features::platform::audit::application::exceptions::AuditError;
use crate::features::platform::audit::application::get_filter_options::use_case::get_audit_filter_options_use_case;
use crate::features::platform::audit::application::mappers::audit_mapper;
use crate::features::platform::audit::domain::entity::audit_event::AuditEvent;
use crate::features::platform::audit::domain::repository::audit_query_port::AuditQueryPort;
use crate::features::platform::audit::domain::valueobjects::audit_filter::AuditFilter;
use crate::shared::dto::PageResponse;

pub async fn find<R: AuditQueryPort>(
    repository: &R,
    filter: AuditFilter,
) -> Result<PageResponse<AuditEventResponse>, AuditError> {
    filter.validate().map_err(AuditError::Validation)?;
    let page: PageResponse<AuditEvent> = repository.search(&filter).await?;
    let content = page.content.iter().map(audit_mapper::to_response).collect();
    Ok(PageResponse::new(content, page.total_elements, page.size, page.number))
}

pub async fn filter_options<R: AuditQueryPort>(
    repository: &R,
    entity_type: Option<&str>,
    entity_id: Option<Uuid>,
    module: Option<&str>,
) -> Result<AuditFilterOptionsResponse, AuditError> {
    Ok(get_audit_filter_options_use_case::execute(repository, entity_type, entity_id, module).await?)
}

pub async fn get<R: AuditQueryPort>(repository: &R, id: Uuid) -> Result<AuditEventResponse, AuditError> {
    let event = repository
        .find_by_id(id)
        .await?
        .ok_or_else(|| AuditError::NotFound("audit.errors.eventNotFound".into()))?;
    Ok(audit_mapper::to_response(&event))
}
