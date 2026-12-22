use laravel::auth::Authenticated;
use laravel::testing::prelude::*;

use crate::infrastructure::web::portal_fixture;
use crate::support::auth::admin_token;
use crate::support::pdf::pdf_text;

async fn download_bytes(download: laravel::http::Download) -> Vec<u8> {
    use laravel::http::IntoResponse;
    let response = download.into_response().into_http();
    laravel::axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body")
        .to_vec()
}

#[laravel::test]
async fn product_endpoints_require_portal_customer(app: Application) {
    app.get("/api/portal/products").await.assert_unauthorized();
    app.get("/api/portal/products/catalog/pdf").await.assert_unauthorized();
    app.get("/api/portal/products")
        .token(admin_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn lists_accessible_products_and_generates_catalog_pdf(app: Application) {
    let fixture = portal_fixture(&app, "Prod").await;
    let response = app.get("/api/portal/products").token(fixture.token.clone()).await;
    response
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", fixture.product.to_string());

    app.get("/api/portal/products?search=NoSuchPortalProduct")
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0);

    let pdf = app
        .get("/api/portal/products/catalog/pdf")
        .token(fixture.token.clone())
        .await;
    pdf.assert_ok()
        .assert_header_contains("content-type", "application/pdf")
        .assert_download("catalogo-comercial.pdf");
    assert!(pdf.text().starts_with("%PDF-"));

    let category_id = response.json()["content"][0]["categoryId"]
        .as_str()
        .expect("category id")
        .to_owned();
    let filtered = app
        .get(&format!(
            "/api/portal/products/catalog/pdf?categoryIds={category_id}"
        ))
        .token(fixture.token.clone())
        .await;
    filtered
        .assert_ok()
        .assert_header_contains("content-type", "application/pdf");
    app.get("/api/portal/products/catalog/pdf?categoryIds=not-a-uuid")
        .token(fixture.token.clone())
        .await
        .assert_bad_request();

    let download =
        app::features::portal::reporting::infrastructure::web::portal_catalog_report_controller::download_catalog_pdf(
            Authenticated(app::shared::infrastructure::security::JwtUser {
                id: fixture.customer,
                email: String::new(),
                role: "PORTAL_CUSTOMER".into(),
            }),
            laravel::http::Query(app::features::portal::application::dto::request::PortalCatalogQuery {
                category_ids: None,
            }),
        )
        .await
        .expect("catalog download");
    let bytes = download_bytes(download).await;
    let text = pdf_text(&bytes);
    assert!(text.contains("Comercial"));
    assert!(text.contains("PortalCat"));
    assert!(text.contains("Product"));
    assert!(text.contains("SKU: PP"));
    assert!(text.contains("10,00"));
    assert!(text.contains("gina 1 de 1"));

    // Product not stocked in an assigned warehouse cannot be ordered.
    let other_warehouse = crate::infrastructure::web::create_warehouse(&app, "Unassigned").await;
    let other_product = crate::infrastructure::web::create_product(&app, "UnassignedProduct").await;
    crate::infrastructure::web::add_stock(&app, other_warehouse, other_product, 5.0).await;
    app.post("/api/portal/orders")
        .token(fixture.token)
        .json(json!({
            "lines": [{ "productId": other_product, "quantity": 1.0, "unitPrice": 10.0 }]
        }))
        .await
        .assert_forbidden();
}
