use app::features::platform::audit::application::get_filter_options::use_case::get_audit_filter_options_use_case;
use app::features::platform::audit::domain::entity::audit_event::AuditEvent;
use app::features::platform::audit::domain::repository::audit_query_port::AuditQueryPort;
use app::features::platform::audit::domain::valueobjects::audit_filter::AuditFilter;
use app::features::platform::audit::domain::valueobjects::audit_filter_options::{
    ActionCount, AuditFilterOptions, DateRange,
};
use app::shared::dto::PageResponse;
use uuid::Uuid;

struct EmptyAuditQuery;

impl AuditQueryPort for EmptyAuditQuery {
    async fn search(&self, _filter: &AuditFilter) -> laravel::Result<PageResponse<AuditEvent>> {
        Ok(PageResponse::new(Vec::new(), 0, 20, 0))
    }

    async fn find_by_id(&self, _id: Uuid) -> laravel::Result<Option<AuditEvent>> {
        Ok(None)
    }

    async fn filter_options(
        &self,
        _entity_type: Option<&str>,
        _entity_id: Option<Uuid>,
        _module: Option<&str>,
    ) -> laravel::Result<AuditFilterOptions> {
        Ok(AuditFilterOptions {
            actions: vec![ActionCount {
                value: "CREATE".to_owned(),
                label_key: "audit.actions.CREATE".to_owned(),
                count: 2,
            }],
            actors: Vec::new(),
            date_range: DateRange { min: None, max: None },
        })
    }
}

#[tokio::test]
async fn maps_filter_options_to_response() {
    let response = get_audit_filter_options_use_case::execute(&EmptyAuditQuery, Some("INVOICE"), None, None)
        .await
        .expect("options");
    assert_eq!(response.actions.len(), 1);
    assert_eq!(response.actions[0].value, "CREATE");
    assert_eq!(response.actions[0].count, 2);
    assert!(response.actors.is_empty());
    assert_eq!(response.date_range.min, None);
}
