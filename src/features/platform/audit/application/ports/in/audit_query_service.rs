use uuid::Uuid;

use crate::features::platform::audit::application::dto::response::audit_event_response::AuditEventResponse;
use crate::features::platform::audit::application::dto::response::audit_filter_options_response::AuditFilterOptionsResponse;
use crate::features::platform::audit::domain::valueobjects::audit_filter::AuditFilter;
use crate::shared::dto::PageResponse;

#[allow(async_fn_in_trait)]
pub trait AuditQueryService {
    async fn find(&self, filter: AuditFilter) -> laravel::Result<PageResponse<AuditEventResponse>>;
    async fn filter_options(
        &self,
        entity_type: Option<&str>,
        entity_id: Option<Uuid>,
        module: Option<&str>,
    ) -> laravel::Result<AuditFilterOptionsResponse>;
    async fn get(&self, id: Uuid) -> laravel::Result<AuditEventResponse>;
}
