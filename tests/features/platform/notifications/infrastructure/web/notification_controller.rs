use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, admin_token, operator_id, operator_token};

async fn insert_notification(
    user_id: Uuid,
    kind: &str,
    title: &str,
    is_read: bool,
    created_at: &str,
) -> laravel::Result<Uuid> {
    let id = Uuid::new_v4();
    laravel::db::query!(
        "INSERT INTO notifications
            (id, user_id, type, title, message, reference_type, reference_id,
             is_read, created_at)
         VALUES
            ({id}, {user_id}, {kind}, {title}, 'Notification body',
             'ORDER', {id}, {is_read}, {created_at}::timestamp)"
    )
    .insert()
    .await?;
    Ok(id)
}

#[laravel::test]
async fn requires_authentication_for_notification_routes(app: Application) {
    app.get("/api/notifications").await.assert_unauthorized();
    app.get("/api/notifications/unread-count").await.assert_unauthorized();
    app.put("/api/notifications/read-all").await.assert_unauthorized();
    app.put(&format!("/api/notifications/{}/read", Uuid::new_v4()))
        .await
        .assert_unauthorized();
    app.get("/api/notifications/preferences").await.assert_unauthorized();
    app.put("/api/notifications/preferences")
        .json(json!({ "enabled": false }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn lists_only_current_user_notifications_and_filters_unread(app: Application) -> laravel::Result<()> {
    let unread_id = insert_notification(
        admin_id(),
        "ORDER_CREATED",
        "Unread order",
        false,
        "2025-01-01 10:00:00",
    )
    .await?;
    let read_id = insert_notification(
        admin_id(),
        "PAYMENT_APPROVED",
        "Read payment",
        true,
        "2025-01-02 10:00:00",
    )
    .await?;
    insert_notification(
        operator_id(),
        "QUOTE_CREATED",
        "Operator quote",
        false,
        "2025-01-03 10:00:00",
    )
    .await?;

    app.get("/api/notifications")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_count(2)
        .assert_json_fragment(json!({
            "id": read_id.to_string(),
            "type": "PAYMENT_APPROVED",
            "title": "Read payment",
            "message": "Notification body",
            "referenceType": "ORDER",
            "isRead": true,
            "createdAt": "2025-01-02T10:00:00"
        }));

    app.get("/api/notifications?unread=true")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.id", unread_id.to_string())
        .assert_json_path("0.isRead", false);

    app.get("/api/notifications?unread=false")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.id", read_id.to_string())
        .assert_json_path("0.isRead", true);

    app.get("/api/notifications/unread-count")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({ "count": 1 }));

    app.get("/api/notifications/unread-count")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json(json!({ "count": 1 }));
    Ok(())
}

#[laravel::test]
async fn marks_owned_notification_as_read_and_rejects_others(app: Application) -> laravel::Result<()> {
    let id = insert_notification(admin_id(), "ORDER_CREATED", "My order", false, "2025-01-01 10:00:00").await?;
    let foreign_id = insert_notification(
        operator_id(),
        "ORDER_CREATED",
        "Their order",
        false,
        "2025-01-02 10:00:00",
    )
    .await?;

    app.put(&format!("/api/notifications/{id}/read"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("id", id.to_string())
        .assert_json_path("isRead", true)
        .assert_json_path_where("readAt", |value: String| !value.is_empty());

    app.assert_database_has("notifications", json!({ "id": id.to_string(), "is_read": true }))
        .await;

    app.put(&format!("/api/notifications/{foreign_id}/read"))
        .token(admin_token())
        .await
        .assert_bad_request();

    app.put(&format!("/api/notifications/{}/read", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();

    app.put("/api/notifications/not-a-uuid/read")
        .token(admin_token())
        .await
        .assert_bad_request();
    Ok(())
}

#[laravel::test]
async fn marks_all_current_user_notifications_as_read(app: Application) -> laravel::Result<()> {
    insert_notification(admin_id(), "ORDER_CREATED", "Admin one", false, "2025-01-01 10:00:00").await?;
    insert_notification(admin_id(), "ORDER_CREATED", "Admin two", false, "2025-01-02 10:00:00").await?;
    let operator_notification =
        insert_notification(operator_id(), "QUOTE_CREATED", "Operator", false, "2025-01-03 10:00:00").await?;

    app.put("/api/notifications/read-all")
        .token(admin_token())
        .await
        .assert_no_content();

    app.get("/api/notifications/unread-count")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({ "count": 0 }));
    app.get("/api/notifications/unread-count")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json(json!({ "count": 1 }));
    app.assert_database_has(
        "notifications",
        json!({ "id": operator_notification.to_string(), "is_read": false }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn manages_notification_preferences(app: Application) -> laravel::Result<()> {
    app.get("/api/notifications/preferences")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("enabled", true)
        .assert_json_path_where("modules", |modules: Vec<serde_json::Value>| {
            modules.iter().any(|module| module["module"] == "COMPANY")
        });

    app.get("/api/notifications/preferences")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "enabled": true,
            "modules": [
                {
                    "module": "FINANCE_TREASURY_PAYABLES",
                    "labelKey": "platform.auth.domains.finance_treasury_payables",
                    "enabled": true
                },
                {
                    "module": "FINANCE_TREASURY_RECEIVABLES",
                    "labelKey": "platform.auth.domains.finance_treasury_receivables",
                    "enabled": true
                }
            ]
        }));

    app.put("/api/notifications/preferences")
        .token(admin_token())
        .json(json!({
            "enabled": false,
            "modules": [{ "module": "CATALOG_PRODUCTS", "enabled": false }]
        }))
        .await
        .assert_ok()
        .assert_json_path("enabled", false)
        .assert_json_fragment(json!({
            "module": "CATALOG_PRODUCTS",
            "enabled": false
        }));

    app.assert_database_has(
        "notification_preferences",
        json!({ "user_id": admin_id().to_string(), "enabled": false }),
    )
    .await;
    app.assert_database_has(
        "notification_module_preferences",
        json!({
            "user_id": admin_id().to_string(),
            "module": "CATALOG_PRODUCTS",
            "enabled": false
        }),
    )
    .await;

    app.put("/api/notifications/preferences")
        .token(admin_token())
        .json(json!({
            "enabled": true,
            "modules": [{ "module": "UNKNOWN_MODULE", "enabled": false }]
        }))
        .await
        .assert_bad_request();

    app.put("/api/notifications/preferences")
        .token(admin_token())
        .json(json!({
            "enabled": true,
            "modules": [{ "enabled": false }]
        }))
        .await
        .assert_bad_request();

    app.put("/api/notifications/preferences")
        .token(operator_token())
        .json(json!({
            "enabled": true,
            "modules": [{ "module": "CATALOG_PRODUCTS", "enabled": false }]
        }))
        .await
        .assert_bad_request();

    app.put("/api/notifications/preferences")
        .token(operator_token())
        .json(json!({ "enabled": false }))
        .await
        .assert_ok()
        .assert_json(json!({
            "enabled": false,
            "modules": [
                {
                    "module": "FINANCE_TREASURY_PAYABLES",
                    "labelKey": "platform.auth.domains.finance_treasury_payables",
                    "enabled": true
                },
                {
                    "module": "FINANCE_TREASURY_RECEIVABLES",
                    "labelKey": "platform.auth.domains.finance_treasury_receivables",
                    "enabled": true
                }
            ]
        }));
    Ok(())
}
