use laravel::testing::prelude::*;

use crate::support::auth::admin_token;

#[laravel::test]
async fn stock_report_endpoints_require_authentication(app: Application) {
    app.get("/api/reports/inventory/stock/pdf").await.assert_unauthorized();
    app.get("/api/reports/inventory/stock/excel")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn stock_report_downloads_pdf_and_excel(app: Application) {
    let pdf = app
        .get("/api/reports/inventory/stock/pdf?withStock=true")
        .token(admin_token())
        .await;
    pdf.assert_ok()
        .assert_header_contains("content-type", "application/pdf")
        .assert_download("stock-almacenes.pdf");
    assert!(pdf.text().as_bytes().starts_with(b"%PDF-"));

    let excel = app
        .get("/api/reports/inventory/stock/excel?lowStock=false")
        .token(admin_token())
        .await;
    excel
        .assert_ok()
        .assert_header_contains(
            "content-type",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        )
        .assert_download("stock-almacenes.xlsx");
    assert!(excel.text().as_bytes().starts_with(b"PK\x03\x04"));
}

#[laravel::test]
async fn stock_report_rejects_invalid_uuid_filters(app: Application) {
    app.get("/api/reports/inventory/stock/pdf?warehouseId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/inventory/stock/excel?categoryId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/inventory/stock/pdf?groupBy=invalid")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn stock_report_accepts_multiple_warehouse_and_category_filters(app: Application) {
    let pdf = app
        .get("/api/reports/inventory/stock/pdf?warehouseId=00000000-0000-0000-0000-000000000001,00000000-0000-0000-0000-000000000002&categoryId=00000000-0000-0000-0000-000000000003&groupBy=product")
        .token(admin_token())
        .await;
    pdf.assert_ok()
        .assert_header_contains("content-type", "application/pdf");
    assert!(pdf.text().as_bytes().starts_with(b"%PDF-"));
}
