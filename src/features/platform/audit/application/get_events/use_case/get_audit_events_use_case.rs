use uuid::Uuid;

use crate::features::platform::audit::application::dto::request::audit_list_query::AuditListQuery;
use crate::features::platform::audit::application::dto::response::audit_event_response::AuditEventResponse;
use crate::features::platform::audit::application::dto::response::audit_filter_options_response::AuditFilterOptionsResponse;
use crate::features::platform::audit::application::exceptions::AuditError;
use crate::features::platform::audit::application::get_filter_options::use_case::get_audit_filter_options_use_case;
use crate::features::platform::audit::application::mappers::audit_mapper;
use crate::features::platform::audit::domain::entity::audit_event::AuditEvent;
use crate::features::platform::audit::domain::repository::audit_query_port::AuditQueryPort;
use crate::features::platform::audit::domain::valueobjects::audit_action;
use crate::features::platform::audit::domain::valueobjects::audit_entity_type;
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

const MAX_PAGE_SIZE: i64 = 100;

fn parse_entity_type(value: Option<&str>) -> Result<Option<String>, AuditError> {
    audit_entity_type::parse(value).map_err(|_| AuditError::Validation("audit.errors.unknownEntityType".into()))
}

fn parse_actions(values: Option<Vec<String>>) -> Result<Vec<String>, AuditError> {
    let Some(values) = values else {
        return Ok(Vec::new());
    };
    let mut result = Vec::new();
    for value in values {
        let parsed =
            audit_action::parse(&value).map_err(|_| AuditError::Validation("audit.errors.unknownAction".into()))?;
        if !result.contains(&parsed) {
            result.push(parsed);
        }
    }
    Ok(result)
}

pub fn filter_from_query(query: AuditListQuery) -> Result<AuditFilter, AuditError> {
    let size = query.size.unwrap_or(20);
    if size > MAX_PAGE_SIZE {
        return Err(AuditError::Validation("audit.errors.invalidPageSize".into()));
    }
    Ok(AuditFilter {
        entity_type: parse_entity_type(query.entity_type.as_deref())?,
        entity_id: query.entity_id,
        module: query.module,
        actions: parse_actions(query.action)?,
        actor_id: query.actor_id,
        from: query.from,
        to: query.to,
        page: query.page.unwrap_or(0),
        size,
    })
}

pub fn parse_entity_type_filter(value: Option<&str>) -> Result<Option<String>, AuditError> {
    parse_entity_type(value)
}
