use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;

#[laravel::test]
async fn movements_report_endpoints_require_authentication(app: Application) {
    app.get("/api/reports/inventory/movements/pdf")
        .await
        .assert_unauthorized();
    app.get("/api/reports/inventory/movements/excel")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn movements_report_downloads_pdf_and_excel(app: Application) {
    let pdf = app
        .get("/api/reports/inventory/movements/pdf?movementType=ENTRY&dateFrom=2000-01-01&dateTo=2100-01-01")
        .token(admin_token())
        .await;
    pdf.assert_ok()
        .assert_header_contains("content-type", "application/pdf")
        .assert_download("historial-movimientos.pdf");
    assert!(pdf.text().as_bytes().starts_with(b"%PDF-"));

    let excel = app
        .get("/api/reports/inventory/movements/excel")
        .token(admin_token())
        .await;
    excel
        .assert_ok()
        .assert_header_contains(
            "content-type",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        )
        .assert_download("historial-movimientos.xlsx");
    assert!(excel.text().as_bytes().starts_with(b"PK\x03\x04"));
}

#[laravel::test]
async fn movements_report_rejects_invalid_uuid_filters(app: Application) {
    app.get("/api/reports/inventory/movements/pdf?warehouseId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/inventory/movements/excel?productId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/inventory/movements/pdf?categoryId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/inventory/movements/excel?movementType=INVALID")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn movements_report_accepts_multiple_filters(app: Application) {
    let pdf = app
        .get(&format!(
            "/api/reports/inventory/movements/pdf?warehouseId={},{}&categoryId={},{}&movementType=ADJUSTMENT,TRANSFER_IN",
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4()
        ))
        .token(admin_token())
        .await;
    pdf.assert_ok()
        .assert_header_contains("content-type", "application/pdf");
    assert!(pdf.text().as_bytes().starts_with(b"%PDF-"));
}
