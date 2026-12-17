use app::features::platform::audit::domain::repository::audit_query_port::AuditQueryPort;
use app::features::platform::audit::domain::valueobjects::audit_filter::AuditFilter;
use app::features::platform::audit::infrastructure::persistence::adapters::postgres_audit_repository_adapter::PostgresAuditRepositoryAdapter;
use laravel::testing::prelude::*;
use uuid::Uuid;

async fn insert_event(id: Uuid, entity_id: Uuid, action: &str, label: &str) -> laravel::Result<()> {
    laravel::db::query!(
        "INSERT INTO audit_events
            (id, module, entity_type, entity_id, entity_label, action, actor_id, actor_name,
             occurred_at, description_key, description_args, metadata, source)
         VALUES
            ({id}, 'sales', 'INVOICE', {entity_id}, {label}, {action}, NULL, 'System',
             '2025-01-01 10:00:00'::timestamp, 'audit.events.test', NULL, NULL, 'WEB')"
    )
    .insert()
    .await?;
    Ok(())
}

#[laravel::test]
async fn adapter_searches_filtered_events(_app: Application) -> laravel::Result<()> {
    let repository = PostgresAuditRepositoryAdapter::new();
    let entity_id = Uuid::new_v4();
    let first_id = Uuid::new_v4();
    let second_id = Uuid::new_v4();
    insert_event(first_id, entity_id, "CREATE", "INV-1").await?;
    insert_event(second_id, entity_id, "CONFIRM", "INV-1").await?;

    let filter = AuditFilter {
        entity_type: Some("INVOICE".to_owned()),
        entity_id: Some(entity_id),
        module: None,
        actions: vec!["CONFIRM".to_owned()],
        actor_id: None,
        from: None,
        to: None,
        page: 0,
        size: 20,
    };
    let page = repository.search(&filter).await?;
    assert_eq!(page.total_elements, 1);
    assert_eq!(page.content.len(), 1);
    assert_eq!(page.content[0].id, second_id);
    assert_eq!(page.content[0].action, "CONFIRM");
    assert_eq!(page.content[0].description_args, Vec::<String>::new());
    Ok(())
}
