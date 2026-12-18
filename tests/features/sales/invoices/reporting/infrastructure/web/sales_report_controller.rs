use app::features::sales::invoices::reporting::infrastructure::web::sales_report_controller::{
    self, SalesReportQuery, TopProductsReportQuery,
};
use laravel::auth::Authenticated;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::invoices::{admin_jwt, create_confirmed_credit_invoice, create_sales_fixture, download_bytes};
use crate::support::auth::{admin_token, operator_token};
use crate::support::pdf::pdf_text;

#[laravel::test]
async fn requires_authentication_for_sales_reports(app: Application) {
    app.get("/api/reports/sales/pdf").await.assert_unauthorized();
    app.get("/api/reports/sales/excel").await.assert_unauthorized();
    app.get("/api/reports/sales/top-products/pdf")
        .await
        .assert_unauthorized();
    app.get("/api/reports/sales/top-products/excel")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn sales_reports_return_downloads_and_content(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    create_confirmed_credit_invoice(&app, &fixture).await;

    let query = format!(
        "dateFrom=2020-01-01&dateTo=2099-12-31&customerIds[]={}&limit=5&groupBy=customer",
        fixture.customer_id
    );
    app.get(&format!("/api/reports/sales/pdf?{query}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_download("ventas-por-cliente.pdf")
        .assert_header("content-type", "application/pdf");
    app.get(&format!("/api/reports/sales/excel?{query}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_download("ventas-por-cliente.xlsx")
        .assert_header(
            "content-type",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        );

    let pdf = sales_report_controller::get_sales_report_pdf(
        Authenticated(admin_jwt()),
        Query(SalesReportQuery {
            date_from: Some("2020-01-01".into()),
            date_to: Some("2099-12-31".into()),
            customer_ids: Some(vec![fixture.customer_id]),
            limit: Some(5),
            group_by: Some("customer".into()),
        }),
    )
    .await
    .expect("sales pdf");
    let bytes = download_bytes(pdf).await;
    assert!(bytes.starts_with(b"%PDF-1."));
    let text = pdf_text(&bytes);
    assert!(text.contains("Ventas por cliente"));
    assert!(text.contains(&fixture.customer_name));

    let excel = sales_report_controller::get_sales_report_excel(
        Authenticated(admin_jwt()),
        Query(SalesReportQuery {
            date_from: Some("2020-01-01".into()),
            date_to: Some("2099-12-31".into()),
            customer_ids: Some(vec![fixture.customer_id]),
            limit: Some(5),
            group_by: Some("customer".into()),
        }),
    )
    .await
    .expect("sales excel");
    let excel_bytes = download_bytes(excel).await;
    assert!(excel_bytes.starts_with(b"PK\x03\x04"));
    assert!(excel_bytes.len() > 500);

    let product_pdf = sales_report_controller::get_sales_report_pdf(
        Authenticated(admin_jwt()),
        Query(SalesReportQuery {
            date_from: Some("2020-01-01".into()),
            date_to: Some("2099-12-31".into()),
            customer_ids: None,
            limit: Some(5),
            group_by: Some("product".into()),
        }),
    )
    .await
    .expect("sales by product");
    let product_text = pdf_text(&download_bytes(product_pdf).await);
    assert!(product_text.contains(&fixture.product_code));
}

#[laravel::test]
async fn top_products_reports_return_downloads_and_content(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    let invoice_line_id = invoice["lines"][0]["id"].as_str().expect("invoice line id");
    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(json!({
            "returnType": "MANUAL",
            "reason": "Damaged goods",
            "lines": [{
                "invoiceLineId": invoice_line_id,
                "productId": fixture.product_id,
                "quantity": 1.0,
                "unitPrice": 10.0,
                "subtotal": 10.0,
                "allocations": [{
                    "warehouseId": fixture.warehouse_id,
                    "allocated": 1.0
                }]
            }]
        }))
        .await
        .assert_created();

    let query = format!(
        "dateFrom=2020-01-01&dateTo=2099-12-31&categoryIds[]={}&limit=5",
        fixture.category_id
    );
    app.get(&format!("/api/reports/sales/top-products/pdf?{query}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_download("productos-mas-vendidos.pdf")
        .assert_header("content-type", "application/pdf");
    app.get(&format!("/api/reports/sales/top-products/excel?{query}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_download("productos-mas-vendidos.xlsx")
        .assert_header(
            "content-type",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        );

    let pdf = sales_report_controller::get_top_products_report_pdf(
        Authenticated(admin_jwt()),
        Query(TopProductsReportQuery {
            date_from: Some("2020-01-01".into()),
            date_to: Some("2099-12-31".into()),
            category_ids: Some(vec![fixture.category_id]),
            limit: Some(5),
        }),
    )
    .await
    .expect("top products pdf");
    let bytes = download_bytes(pdf).await;
    assert!(bytes.starts_with(b"%PDF-1."));
    let text = pdf_text(&bytes);
    assert!(text.contains("Productos m"));
    assert!(text.contains(&fixture.product_code));
    assert!(text.contains("Devoluciones: $10,00"));
    assert!(text.contains("Neto: $10,00"));

    let excel = sales_report_controller::get_top_products_report_excel(
        Authenticated(admin_jwt()),
        Query(TopProductsReportQuery {
            date_from: Some("2020-01-01".into()),
            date_to: Some("2099-12-31".into()),
            category_ids: Some(vec![fixture.category_id]),
            limit: Some(5),
        }),
    )
    .await
    .expect("top products excel");
    let excel_bytes = download_bytes(excel).await;
    assert!(excel_bytes.starts_with(b"PK\x03\x04"));
    assert!(excel_bytes.len() > 500);
}
