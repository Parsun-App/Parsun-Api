use laravel::testing::prelude::*;

#[laravel::test]
async fn allows_cross_origin_api_requests(app: Application) {
    app.get("/api/version")
        .header("Origin", "http://localhost:4200")
        .await
        .assert_ok()
        .assert_header_present("access-control-allow-origin");
}

#[laravel::test]
async fn responds_to_cors_preflight(app: Application) {
    app.request(laravel::http::Method::OPTIONS, "/api/categories")
        .header("Origin", "http://localhost:4200")
        .header("Access-Control-Request-Method", "POST")
        .await
        .assert_header_present("access-control-allow-origin");
}
