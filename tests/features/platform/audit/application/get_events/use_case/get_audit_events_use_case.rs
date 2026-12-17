use std::sync::Mutex;

use app::features::platform::audit::application::exceptions::AuditError;
use app::features::platform::audit::application::get_events::use_case::get_audit_events_use_case;
use app::features::platform::audit::domain::entity::audit_event::AuditEvent;
use app::features::platform::audit::domain::repository::audit_query_port::AuditQueryPort;
use app::features::platform::audit::domain::valueobjects::audit_filter::AuditFilter;
use app::features::platform::audit::domain::valueobjects::audit_filter_options::{
    ActionCount, ActorCount, AuditFilterOptions, DateRange,
};
use app::shared::dto::PageResponse;
use uuid::Uuid;

fn event(id: Uuid, entity_id: Uuid) -> AuditEvent {
    AuditEvent {
        id,
        company_id: Uuid::parse_str("92000000-0000-0000-0000-000000000001").expect("company"),
        module: "sales".to_owned(),
        entity_type: "INVOICE".to_owned(),
        entity_id,
        entity_label: "INV-1".to_owned(),
        secondary_label: Some("Customer".to_owned()),
        action: "CONFIRM".to_owned(),
        actor_id: None,
        actor_name: "System".to_owned(),
        actor_photo_url: None,
        occurred_at: "2025-01-01T10:00:00Z".to_owned(),
        description_key: "audit.events.confirm.description".to_owned(),
        description_args: vec!["INV-1".to_owned()],
        metadata: serde_json::json!({ "source": "test" }),
        source: "WEB".to_owned(),
    }
}

struct FakeAuditQuery {
    events: Mutex<Vec<AuditEvent>>,
    options: AuditFilterOptions,
}

impl FakeAuditQuery {
    fn new(events: Vec<AuditEvent>) -> Self {
        Self {
            events: Mutex::new(events),
            options: AuditFilterOptions {
                actions: vec![ActionCount {
                    value: "CONFIRM".to_owned(),
                    label_key: "audit.actions.CONFIRM".to_owned(),
                    count: 1,
                }],
                actors: vec![ActorCount {
                    id: Uuid::new_v4(),
                    name: "System".to_owned(),
                    photo_url: None,
                    count: 1,
                }],
                date_range: DateRange {
                    min: Some("2025-01-01T00:00:00Z".to_owned()),
                    max: Some("2025-01-02T00:00:00Z".to_owned()),
                },
            },
        }
    }
}

impl AuditQueryPort for FakeAuditQuery {
    async fn search(&self, filter: &AuditFilter) -> laravel::Result<PageResponse<AuditEvent>> {
        let events = self.events.lock().expect("lock").clone();
        Ok(PageResponse::new(events, 1, filter.size, filter.page))
    }

    async fn find_by_id(&self, id: Uuid) -> laravel::Result<Option<AuditEvent>> {
        Ok(self
            .events
            .lock()
            .expect("lock")
            .iter()
            .find(|event| event.id == id)
            .cloned())
    }

    async fn filter_options(
        &self,
        _entity_type: Option<&str>,
        _entity_id: Option<Uuid>,
        _module: Option<&str>,
    ) -> laravel::Result<AuditFilterOptions> {
        Ok(self.options.clone())
    }
}

fn filter() -> AuditFilter {
    AuditFilter {
        entity_type: Some("INVOICE".to_owned()),
        entity_id: Some(Uuid::new_v4()),
        module: None,
        actions: Vec::new(),
        actor_id: None,
        from: None,
        to: None,
        page: 0,
        size: 20,
    }
}

#[tokio::test]
async fn find_validates_and_maps_paged_events() {
    let id = Uuid::new_v4();
    let repository = FakeAuditQuery::new(vec![event(id, Uuid::new_v4())]);

    let page = get_audit_events_use_case::find(&repository, filter())
        .await
        .expect("page");

    assert_eq!(page.total_elements, 1);
    assert_eq!(page.content.len(), 1);
    assert_eq!(page.content[0].id, id);
    assert_eq!(page.content[0].action, "CONFIRM");
    assert_eq!(page.content[0].actor.name, "System");
}

#[tokio::test]
async fn find_rejects_invalid_filter() {
    let repository = FakeAuditQuery::new(Vec::new());
    let mut invalid = filter();
    invalid.entity_id = None;
    let error = get_audit_events_use_case::find(&repository, invalid)
        .await
        .expect_err("invalid filter");
    assert!(matches!(error, AuditError::Validation(message) if message == "audit.errors.entityRequired"));
}

#[tokio::test]
async fn get_returns_event_or_not_found() {
    let id = Uuid::new_v4();
    let repository = FakeAuditQuery::new(vec![event(id, Uuid::new_v4())]);

    let response = get_audit_events_use_case::get(&repository, id).await.expect("event");
    assert_eq!(response.id, id);
    assert_eq!(response.entity_label, "INV-1");
    assert_eq!(response.description_args, vec!["INV-1".to_owned()]);

    let error = get_audit_events_use_case::get(&repository, Uuid::new_v4())
        .await
        .expect_err("missing");
    assert!(matches!(error, AuditError::NotFound(_)));
}

#[tokio::test]
async fn filter_options_maps_repository_options() {
    let repository = FakeAuditQuery::new(Vec::new());
    let response = get_audit_events_use_case::filter_options(&repository, Some("INVOICE"), None, None)
        .await
        .expect("options");
    assert_eq!(response.actions.len(), 1);
    assert_eq!(response.actions[0].label_key, "audit.actions.CONFIRM");
    assert_eq!(response.actors.len(), 1);
    assert_eq!(response.date_range.min.as_deref(), Some("2025-01-01T00:00:00Z"));
}
