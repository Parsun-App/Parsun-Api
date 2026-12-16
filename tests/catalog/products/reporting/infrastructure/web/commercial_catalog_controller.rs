use laravel::testing::prelude::*;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, create_price_type, unique_name};

#[laravel::test]
async fn requires_authentication_for_commercial_catalog_pdf(app: Application) {
    app.get("/api/reports/inventory/commercial-catalog/pdf")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn downloads_commercial_catalog_pdf(app: Application) {
    let category_id = create_category(&app, &unique_name("Pdf Cat")).await;
    let price_type_id = create_price_type(&app, &unique_name("Pdf PT")).await;
    let prefix = unique_name("PdfCatalog").replace(' ', "-");
    let code = unique_name("PDFSKU").replace(' ', "-").to_uppercase();
    let product_name = format!("{prefix} Product");

    app.post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": code,
            "name": product_name,
            "categoryId": category_id.to_string(),
            "productPrices": [{
                "priceTypeId": price_type_id.to_string(),
                "price": 12.5
            }]
        }))
        .await
        .assert_created();

    let response = app
        .get(&format!(
            "/api/reports/inventory/commercial-catalog/pdf?search={prefix}&priceTypeId={price_type_id}"
        ))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_header_contains("content-type", "application/pdf")
        .assert_download("catalogo-comercial.pdf");
    assert!(response.text().as_bytes().starts_with(b"%PDF-"));
}
