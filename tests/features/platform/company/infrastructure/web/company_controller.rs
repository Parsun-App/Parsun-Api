use laravel::http::client::Attachment;
use laravel::testing::prelude::*;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::unique_name;

fn valid_company_payload(legal_name: &str) -> serde_json::Value {
    json!({
        "legalName": legal_name,
        "tradeName": "Parsun Demo",
        "taxId": "J-12345678-9",
        "email": "company@parsun.local",
        "phone": "+58-212-1234567",
        "website": "https://parsun.local",
        "address": {
            "street": "Avenida Principal",
            "city": "Caracas",
            "region": "Distrito Capital",
            "country": "Venezuela",
            "postalCode": "1010"
        }
    })
}

#[laravel::test]
async fn requires_authentication_for_company_routes(app: Application) {
    app.get("/api/company").await.assert_unauthorized();
    app.put("/api/company")
        .json(valid_company_payload("No Auth"))
        .await
        .assert_unauthorized();
    app.get("/api/company/logo").await.assert_unauthorized();
    app.post("/api/company/pdf-logo/preview").await.assert_unauthorized();
}

#[laravel::test]
async fn operator_without_permissions_is_forbidden(app: Application) {
    app.get("/api/company").token(operator_token()).await.assert_forbidden();
    app.put("/api/company")
        .token(operator_token())
        .json(valid_company_payload("Operator"))
        .await
        .assert_forbidden();
    app.get("/api/company/logo")
        .token(operator_token())
        .await
        .assert_forbidden();
    app.delete("/api/company/pdf-logo")
        .token(operator_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn admin_gets_the_installation_company(app: Application) {
    app.get("/api/company")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "id": "92000000-0000-0000-0000-000000000001",
            "legalName": "Parsun Demo, C.A.",
            "address": {
                "city": "Caracas",
                "country": "Venezuela"
            }
        }));
}

#[laravel::test]
async fn admin_updates_company_and_persists_it(app: Application) {
    let legal_name = unique_name("Updated Company");

    app.put("/api/company")
        .token(admin_token())
        .json(valid_company_payload(&legal_name))
        .await
        .assert_ok()
        .assert_json(json!({
            "legalName": legal_name,
            "tradeName": "Parsun Demo",
            "email": "company@parsun.local",
            "website": "https://parsun.local",
            "address": {
                "city": "Caracas",
                "postalCode": "1010"
            }
        }));

    app.assert_database_has(
        "companies",
        json!({
            "singleton_key": 1,
            "legal_name": legal_name,
            "trade_name": "Parsun Demo",
            "city": "Caracas",
            "postal_code": "1010"
        }),
    )
    .await;
}

#[laravel::test]
async fn rejects_invalid_company_updates(app: Application) {
    app.put("/api/company")
        .token(admin_token())
        .json(json!({ "legalName": "   ", "address": {} }))
        .await
        .assert_bad_request();

    app.put("/api/company")
        .token(admin_token())
        .json(json!({ "legalName": "Company" }))
        .await
        .assert_bad_request();

    let mut invalid_website = valid_company_payload("Company");
    invalid_website["website"] = json!("ftp://bad.example");
    app.put("/api/company")
        .token(admin_token())
        .json(invalid_website)
        .await
        .assert_bad_request();

    let mut invalid_email = valid_company_payload("Company");
    invalid_email["email"] = json!("missing-at-sign");
    app.put("/api/company")
        .token(admin_token())
        .json(invalid_email)
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn uploads_serves_and_deletes_company_logo(app: Application) {
    app.get("/api/company/logo")
        .token(admin_token())
        .await
        .assert_not_found();

    app.post("/api/company/logo")
        .token(admin_token())
        .attach("file", Attachment::from_data(vec![137, 80, 78, 71], "logo.png"))
        .await
        .assert_ok()
        .assert_json_path_where("logoPath", |path: String| path.starts_with("company/"));

    app.get("/api/company/logo")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header("cache-control", "no-store")
        .assert_header("x-content-type-options", "nosniff");

    app.delete("/api/company/logo")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({ "logoPath": null }));

    app.get("/api/company/logo")
        .token(admin_token())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn rejects_missing_or_empty_logo_upload(app: Application) {
    app.post("/api/company/logo")
        .token(admin_token())
        .await
        .assert_bad_request();

    app.post("/api/company/logo")
        .token(admin_token())
        .attach("file", Attachment::from_data(Vec::<u8>::new(), "empty.png"))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn uploads_and_deletes_pdf_logo_independently(app: Application) {
    app.post("/api/company/pdf-logo")
        .token(admin_token())
        .attach("file", Attachment::from_data(vec![1, 2, 3], "pdf-logo.png"))
        .await
        .assert_ok()
        .assert_json(json!({ "logoPath": null }))
        .assert_json_path_where("pdfLogoPath", |path: String| path.starts_with("company/"));

    app.get("/api/company/pdf-logo").token(admin_token()).await.assert_ok();

    app.delete("/api/company/pdf-logo")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({ "logoPath": null, "pdfLogoPath": null }));

    app.get("/api/company/pdf-logo")
        .token(admin_token())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn previews_company_pdf_logo(app: Application) {
    let response = app
        .post("/api/company/pdf-logo/preview")
        .token(admin_token())
        .attach("file", Attachment::from_data(vec![1, 2, 3], "logo.png"))
        .form([("removePdfLogo", "true"), ("removeLogo", "false")])
        .await;

    response
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header("cache-control", "no-store")
        .assert_header("x-content-type-options", "nosniff");
    assert!(response.text().starts_with("%PDF-1.4"));
}
