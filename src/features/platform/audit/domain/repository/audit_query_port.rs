use uuid::Uuid;

use crate::features::platform::audit::domain::entity::audit_event::AuditEvent;
use crate::features::platform::audit::domain::valueobjects::audit_filter::AuditFilter;
use crate::features::platform::audit::domain::valueobjects::audit_filter_options::AuditFilterOptions;
use crate::shared::dto::PageResponse;

#[allow(async_fn_in_trait)]
pub trait AuditQueryPort {
    async fn search(&self, filter: &AuditFilter) -> laravel::Result<PageResponse<AuditEvent>>;
    async fn find_by_id(&self, id: Uuid) -> laravel::Result<Option<AuditEvent>>;
    async fn filter_options(
        &self,
        entity_type: Option<&str>,
        entity_id: Option<Uuid>,
        module: Option<&str>,
    ) -> laravel::Result<AuditFilterOptions>;
}
