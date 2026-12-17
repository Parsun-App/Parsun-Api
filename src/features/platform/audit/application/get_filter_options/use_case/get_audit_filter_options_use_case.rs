use uuid::Uuid;

use crate::features::platform::audit::application::dto::response::audit_filter_options_response::AuditFilterOptionsResponse;
use crate::features::platform::audit::application::exceptions::AuditError;
use crate::features::platform::audit::application::mappers::audit_mapper;
use crate::features::platform::audit::domain::repository::audit_query_port::AuditQueryPort;

pub async fn execute<R: AuditQueryPort>(
    repository: &R,
    entity_type: Option<&str>,
    entity_id: Option<Uuid>,
    module: Option<&str>,
) -> Result<AuditFilterOptionsResponse, AuditError> {
    let options = repository
        .filter_options(entity_type, entity_id, module)
        .await?;
    Ok(audit_mapper::options_to_response(options))
}
