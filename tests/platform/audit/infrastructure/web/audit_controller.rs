use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, admin_token, operator_token};

struct AuditFixture {
    id: Uuid,
    entity_id: Uuid,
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
            ({id}, {module}, {entity_type}, {entity_id}, 'INV-100', 'Customer',
             {action}, {actor_id}, {actor_name}, {occurred_at}::timestamp,
             'audit.events.confirm.description',
             to_jsonb(ARRAY['INV-100']::text[]),
             jsonb_build_object('test', true), 'WEB')"
    )
    .insert()
    .await?;
    Ok(id)
}

async fn seed_audit_events() -> laravel::Result<AuditFixture> {
    let entity_id = Uuid::new_v4();
    let id = insert_event(
        entity_id,
        "sales",
        "INVOICE",
        "CONFIRM",
        Some(admin_id()),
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
        "2025-01-02 10:00:00",
    )
    .await?;
    insert_event(
        Uuid::new_v4(),
        "inventory",
        "PRODUCT",
        "EDIT",
        None,
        "Sistema",
        "2025-01-03 10:00:00",
    )
    .await?;
    Ok(AuditFixture { id, entity_id })
}

#[laravel::test]
async fn requires_authentication_for_audit_routes(app: Application) {
    app.get("/api/audit-events").await.assert_unauthorized();
    app.get("/api/audit-events/filter-options").await.assert_unauthorized();
    app.get(&format!("/api/audit-events/{}", Uuid::new_v4()))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn operator_without_audit_permission_is_forbidden(app: Application) {
    app.get("/api/audit-events?module=sales")
        .token(operator_token())
        .await
        .assert_forbidden();
    app.get("/api/audit-events/filter-options?module=sales")
        .token(operator_token())
        .await
        .assert_forbidden();
    app.get(&format!("/api/audit-events/{}", Uuid::new_v4()))
        .token(operator_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn admin_lists_events_for_a_record_with_pagination(app: Application) -> laravel::Result<()> {
    let fixture = seed_audit_events().await?;

    app.get(&format!(
        "/api/audit-events?entityType=INVOICE&entityId={}&page=0&size=1",
        fixture.entity_id
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json(json!({
        "totalElements": 2,
        "totalPages": 2,
        "size": 1,
        "number": 0,
        "first": true,
        "last": false,
        "empty": false
    }))
    .assert_json_count_at("content", 1)
    .assert_json_path("content.0.action", "CREATE")
    .assert_json_path("content.0.entityType", "INVOICE")
    .assert_json_path("content.0.entityLabel", "INV-100")
    .assert_json_path("content.0.secondaryLabel", "Customer")
    .assert_json_path("content.0.actor.name", "Sistema")
    .assert_json_path("content.0.descriptionKey", "audit.events.confirm.description")
    .assert_json_path("content.0.descriptionArgs", json!(["INV-100"]));
    Ok(())
}

#[laravel::test]
async fn admin_filters_events_by_module_action_and_actor(app: Application) -> laravel::Result<()> {
    let fixture = seed_audit_events().await?;

    app.get("/api/audit-events?module=inventory")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.action", "EDIT")
        .assert_json_path("content.0.entityType", "PRODUCT");

    app.get(&format!(
        "/api/audit-events?entityType=INVOICE&entityId={}&actorId={}",
        fixture.entity_id,
        admin_id()
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 1)
    .assert_json_path("content.0.action", "CONFIRM")
    .assert_json_path("content.0.actor.id", admin_id().to_string())
    .assert_json_path("content.0.metadata.test", true);

    app.get(&format!(
        "/api/audit-events?module=sales&from=2025-01-02&to=2025-01-02&actorId={}",
        admin_id()
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 0);
    Ok(())
}

#[laravel::test]
async fn admin_rejects_invalid_audit_filters(app: Application) {
    app.get("/api/audit-events")
        .token(admin_token())
        .await
        .assert_bad_request();

    app.get("/api/audit-events?entityType=INVOICE")
        .token(admin_token())
        .await
        .assert_bad_request();

    app.get("/api/audit-events?entityType=UNKNOWN&entityId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();

    app.get(&format!(
        "/api/audit-events?entityType=INVOICE&entityId={}&size=101",
        Uuid::new_v4()
    ))
    .token(admin_token())
    .await
    .assert_bad_request();

    app.get(&format!(
        "/api/audit-events?entityType=INVOICE&entityId={}&size=0",
        Uuid::new_v4()
    ))
    .token(admin_token())
    .await
    .assert_bad_request();

    app.get(&format!(
        "/api/audit-events?entityType=INVOICE&entityId={}&from=2025-02-01&to=2025-01-01",
        Uuid::new_v4()
    ))
    .token(admin_token())
    .await
    .assert_bad_request();
}

#[laravel::test]
async fn admin_gets_filter_options_for_a_record(app: Application) -> laravel::Result<()> {
    let fixture = seed_audit_events().await?;

    app.get(&format!(
        "/api/audit-events/filter-options?entityType=INVOICE&entityId={}",
        fixture.entity_id
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("actions.0.value", "CONFIRM")
    .assert_json_path("actions.0.labelKey", "audit.actions.CONFIRM")
    .assert_json_path("actions.0.count", 1)
    .assert_json_path("actions.1.value", "CREATE")
    .assert_json_path("actors.0.id", admin_id().to_string())
    .assert_json_path("actors.0.name", "Gabriel")
    .assert_json_path("actors.0.count", 1)
    .assert_json_path("dateRange.min", "2025-01-01T10:00:00Z")
    .assert_json_path("dateRange.max", "2025-01-02T10:00:00Z");

    app.get("/api/audit-events/filter-options?entityType=UNKNOWN")
        .token(admin_token())
        .await
        .assert_bad_request();
    Ok(())
}

#[laravel::test]
async fn admin_gets_event_detail_and_missing_errors(app: Application) -> laravel::Result<()> {
    let fixture = seed_audit_events().await?;

    app.get(&format!("/api/audit-events/{}", fixture.id))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "id": fixture.id.to_string(),
            "module": "sales",
            "entityType": "INVOICE",
            "entityId": fixture.entity_id.to_string(),
            "entityLabel": "INV-100",
            "secondaryLabel": "Customer",
            "action": "CONFIRM",
            "actor": {
                "id": admin_id().to_string(),
                "name": "Gabriel",
                "photoUrl": null
            },
            "occurredAt": "2025-01-01T10:00:00Z",
            "descriptionKey": "audit.events.confirm.description",
            "descriptionArgs": ["INV-100"],
            "metadata": { "test": true }
        }));

    app.get(&format!("/api/audit-events/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();

    app.get("/api/audit-events/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    Ok(())
}
