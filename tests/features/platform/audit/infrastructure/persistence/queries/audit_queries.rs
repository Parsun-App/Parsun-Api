use app::features::platform::audit::domain::repository::audit_query_port::AuditQueryPort;
use app::features::platform::audit::domain::valueobjects::audit_filter::AuditFilter;
use app::features::platform::audit::infrastructure::persistence::queries::audit_queries::AuditQueries;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_id;

struct InsertedAudit {
    id: Uuid,
    entity_id: Uuid,
    actor_id: Uuid,
}

async fn insert_event(
    entity_id: Uuid,
    module: &str,
    entity_type: &str,
    action: &str,
    actor_id: Option<Uuid>,
    actor_name: &str,
    occurred_at: &str,
) -> laravel::Result<Uuid> {
    let id = Uuid::new_v4();
    laravel::db::query!(
        "INSERT INTO audit_events
            (id, module, entity_type, entity_id, entity_label, entity_secondary_label,
             action, actor_id, actor_name, occurred_at, description_key,
             description_args, metadata, source)
         VALUES
            ({id}, {module}, {entity_type}, {entity_id}, 'INV-1', 'Customer',
             {action}, {actor_id}, {actor_name}, {occurred_at}::timestamp,
             'audit.events.confirm.description',
             to_jsonb(ARRAY['INV-1']::text[]),
             jsonb_build_object('test', true), 'WEB')"
    )
    .insert()
    .await?;
    Ok(id)
}

async fn setup_events() -> laravel::Result<InsertedAudit> {
    let entity_id = Uuid::new_v4();
    let actor_id = admin_id();
    let id = insert_event(
        entity_id,
        "sales",
        "INVOICE",
        "CONFIRM",
        Some(actor_id),
        "Gabriel",
        "2025-01-01 10:00:00",
    )
    .await?;
    insert_event(
        entity_id,
        "sales",
        "INVOICE",
        "CREATE",
        None,
        "Sistema",
        "2025-01-02 12:00:00",
    )
    .await?;
    insert_event(
        Uuid::new_v4(),
        "inventory",
        "PRODUCT",
        "EDIT",
        None,
        "Sistema",
        "2025-01-03 09:00:00",
    )
    .await?;
    Ok(InsertedAudit {
        id,
        entity_id,
        actor_id,
    })
}

#[laravel::test]
async fn searches_by_entity_action_actor_and_date(_app: Application) -> laravel::Result<()> {
    let fixture = setup_events().await?;
    let repository = AuditQueries::new();

    let by_entity = repository
        .search(&AuditFilter {
            entity_type: Some("INVOICE".to_owned()),
            entity_id: Some(fixture.entity_id),
            module: None,
            actions: Vec::new(),
            actor_id: None,
            from: None,
            to: None,
            page: 0,
            size: 20,
        })
        .await?;
    assert_eq!(by_entity.total_elements, 2);
    assert_eq!(by_entity.content.len(), 2);
    assert_eq!(by_entity.content[0].action, "CREATE");
    assert_eq!(by_entity.content[1].action, "CONFIRM");
    assert_eq!(by_entity.content[1].actor_id, Some(fixture.actor_id));
    assert_eq!(by_entity.content[1].description_args, vec!["INV-1".to_owned()]);
    assert_eq!(by_entity.content[1].metadata["test"], true);

    let by_action = repository
        .search(&AuditFilter {
            entity_type: Some("INVOICE".to_owned()),
            entity_id: Some(fixture.entity_id),
            module: None,
            actions: vec!["CONFIRM".to_owned()],
            actor_id: Some(fixture.actor_id),
            from: None,
            to: None,
            page: 0,
            size: 20,
        })
        .await?;
    assert_eq!(by_action.total_elements, 1);
    assert_eq!(by_action.content[0].action, "CONFIRM");

    let by_date = repository
        .search(&AuditFilter {
            entity_type: None,
            entity_id: None,
            module: Some("sales".to_owned()),
            actions: Vec::new(),
            actor_id: None,
            from: Some("2025-01-02".to_owned()),
            to: Some("2025-01-02".to_owned()),
            page: 0,
            size: 20,
        })
        .await?;
    assert_eq!(by_date.total_elements, 1);
    assert_eq!(by_date.content[0].action, "CREATE");

    let paged = repository
        .search(&AuditFilter {
            entity_type: None,
            entity_id: None,
            module: Some("sales".to_owned()),
            actions: Vec::new(),
            actor_id: None,
            from: None,
            to: None,
            page: 1,
            size: 1,
        })
        .await?;
    assert_eq!(paged.total_elements, 2);
    assert_eq!(paged.content.len(), 1);
    assert_eq!(paged.number, 1);
    Ok(())
}

#[laravel::test]
async fn finds_event_by_id_and_builds_filter_options(_app: Application) -> laravel::Result<()> {
    let fixture = setup_events().await?;
    let repository = AuditQueries::new();

    let found = repository.find_by_id(fixture.id).await?.expect("event");
    assert_eq!(found.id, fixture.id);
    assert_eq!(found.entity_id, fixture.entity_id);
    assert_eq!(found.secondary_label.as_deref(), Some("Customer"));

    assert!(repository.find_by_id(Uuid::new_v4()).await?.is_none());

    let options = repository
        .filter_options(Some("INVOICE"), Some(fixture.entity_id), None)
        .await?;
    let actions: Vec<(&str, i64)> = options
        .actions
        .iter()
        .map(|action| (action.value.as_str(), action.count))
        .collect();
    assert_eq!(actions, vec![("CONFIRM", 1), ("CREATE", 1)]);
    assert_eq!(options.actors.len(), 1);
    assert_eq!(options.actors[0].id, fixture.actor_id);
    assert_eq!(options.actors[0].name, "Gabriel");
    assert_eq!(options.date_range.min.as_deref(), Some("2025-01-01T10:00:00Z"));
    assert_eq!(options.date_range.max.as_deref(), Some("2025-01-02T12:00:00Z"));
    Ok(())
}
