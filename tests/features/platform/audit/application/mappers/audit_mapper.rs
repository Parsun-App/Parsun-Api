use app::features::platform::audit::application::mappers::audit_mapper;
use app::features::platform::audit::domain::entity::audit_event::AuditEvent;
use app::features::platform::audit::domain::valueobjects::audit_filter_options::{
    ActionCount, ActorCount, AuditFilterOptions, DateRange,
};
use uuid::Uuid;

#[test]
fn maps_event_to_response_preserving_actor_and_metadata() {
    let id = Uuid::new_v4();
    let entity_id = Uuid::new_v4();
    let actor_id = Uuid::new_v4();
    let event = AuditEvent {
        id,
        company_id: Uuid::new_v4(),
        module: "sales".to_owned(),
        entity_type: "INVOICE".to_owned(),
        entity_id,
        entity_label: "INV-42".to_owned(),
        secondary_label: Some("Customer".to_owned()),
        action: "CONFIRM".to_owned(),
        actor_id: Some(actor_id),
        actor_name: "Gabriel".to_owned(),
        actor_photo_url: Some("/users/photo".to_owned()),
        occurred_at: "2025-01-01T10:00:00Z".to_owned(),
        description_key: "audit.events.confirm.description".to_owned(),
        description_args: vec!["INV-42".to_owned()],
        metadata: serde_json::json!({ "total": 10 }),
        source: "WEB".to_owned(),
    };

    let response = audit_mapper::to_response(&event);
    assert_eq!(response.id, id);
    assert_eq!(response.module, "sales");
    assert_eq!(response.entity_id, entity_id);
    assert_eq!(response.secondary_label.as_deref(), Some("Customer"));
    assert_eq!(response.actor.id, Some(actor_id));
    assert_eq!(response.actor.name, "Gabriel");
    assert_eq!(response.actor.photo_url.as_deref(), Some("/users/photo"));
    assert_eq!(response.description_args, vec!["INV-42".to_owned()]);
    assert_eq!(response.metadata["total"], 10);
}

#[test]
fn maps_filter_options_to_response() {
    let actor_id = Uuid::new_v4();
    let options = AuditFilterOptions {
        actions: vec![ActionCount {
            value: "CONFIRM".to_owned(),
            label_key: "audit.actions.CONFIRM".to_owned(),
            count: 3,
        }],
        actors: vec![ActorCount {
            id: actor_id,
            name: "Gabriel".to_owned(),
            photo_url: None,
            count: 2,
        }],
        date_range: DateRange {
            min: Some("2025-01-01T00:00:00Z".to_owned()),
            max: Some("2025-01-02T00:00:00Z".to_owned()),
        },
    };

    let response = audit_mapper::options_to_response(options);
    assert_eq!(response.actions[0].value, "CONFIRM");
    assert_eq!(response.actions[0].label_key, "audit.actions.CONFIRM");
    assert_eq!(response.actions[0].count, 3);
    assert_eq!(response.actors[0].id, actor_id);
    assert_eq!(response.actors[0].name, "Gabriel");
    assert_eq!(response.date_range.min.as_deref(), Some("2025-01-01T00:00:00Z"));
    assert_eq!(response.date_range.max.as_deref(), Some("2025-01-02T00:00:00Z"));
}
