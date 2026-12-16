use laravel::testing::prelude::*;

use crate::infrastructure::web::portal_fixture;
use crate::support::auth::admin_token;
use crate::support::pdf::pdf_text;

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
        .assert_header_contains("content-type", "application/pdf");
    assert!(pdf.text().starts_with("%PDF-"));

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
