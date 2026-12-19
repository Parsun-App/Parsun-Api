use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::infrastructure::web::portal_fixture;
use crate::support::auth::admin_token;

#[laravel::test]
async fn notification_endpoints_require_portal_customer(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/portal/notifications").await.assert_unauthorized();
    app.get("/api/portal/notifications/unread-count")
        .await
        .assert_unauthorized();
    app.put("/api/portal/notifications/read-all")
        .await
        .assert_unauthorized();
    app.put(&format!("/api/portal/notifications/{id}/read"))
        .await
        .assert_unauthorized();
    app.get("/api/portal/notifications")
        .token(admin_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn lists_customer_notifications_and_marks_them_read(app: Application) -> laravel::Result<()> {
    let fixture = portal_fixture(&app, "Notif").await;
    app.get("/api/portal/notifications")
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_count(2);
    app.get("/api/portal/notifications?unread=true")
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_count(2);
    app.get("/api/portal/notifications/unread-count")
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_path("count", 2);
    app.put("/api/portal/notifications/read-all")
        .token(fixture.token.clone())
        .await
        .assert_no_content();
    app.get("/api/portal/notifications?unread=true")
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json(json!([]));
    app.get("/api/portal/notifications?unread=false")
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_count(2);
    app.get("/api/portal/notifications/unread-count")
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_path("count", 0);
    app.get("/api/portal/notifications?unread=true")
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json(json!([]));
    app.put(&format!("/api/portal/notifications/{}/read", Uuid::new_v4()))
        .token(fixture.token.clone())
        .await
        .assert_bad_request();
    app.put("/api/portal/notifications/not-a-uuid/read")
        .token(fixture.token)
        .await
        .assert_bad_request();
    Ok(())
}
