use laravel::Application;
use laravel::testing::prelude::*;
use uuid::Uuid;
#[laravel::test]
async fn sales_routes_are_all_protected(app: Application) {
    let id = Uuid::new_v4();
    let paths = [
        "/api/orders".to_owned(),
        format!("/api/orders/{id}"),
        format!("/api/reports/orders/{id}/pdf"),
        "/api/reports/orders/pdf".to_owned(),
        "/api/quotes".to_owned(),
        format!("/api/quotes/{id}"),
        format!("/api/reports/quotes/{id}/pdf"),
        "/api/reports/quotes/pdf".to_owned(),
    ];
    for path in paths {
        app.get(&path).await.assert_unauthorized();
    }
    app.post("/api/orders").json(json!({})).await.assert_unauthorized();
    app.post("/api/quotes").json(json!({})).await.assert_unauthorized();
    app.put(&format!("/api/quotes/{id}/cancel"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/orders/{id}/confirm"))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/orders/{id}/convert-to-invoice"))
        .json(json!({}))
        .await
        .assert_unauthorized();
}
