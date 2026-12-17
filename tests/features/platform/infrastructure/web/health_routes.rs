use laravel::testing::prelude::*;

#[laravel::test]
async fn health_endpoints_report_up(app: Application) {
    app.get("/up").await.assert_ok();
    app.get("/actuator/health")
        .await
        .assert_ok()
        .assert_json(json!({ "status": "UP" }));
}
