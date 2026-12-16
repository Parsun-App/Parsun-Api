use laravel::testing::prelude::*;

mod support;

#[laravel::test]
async fn version_endpoint_reports_framework_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn health_endpoints_report_up(app: Application) {
    app.get("/up").await.assert_ok();
    app.get("/actuator/health")
        .await
        .assert_ok()
        .assert_json(json!({ "status": "UP" }));
}
