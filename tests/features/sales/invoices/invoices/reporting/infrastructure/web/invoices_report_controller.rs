use app::features::sales::invoices::invoices::reporting::infrastructure::web::invoices_report_controller::{
    self, InvoicesReportPdfQuery,
};
use laravel::auth::Authenticated;
use laravel::routing::Params;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::invoices::{admin_jwt, create_draft_invoice, create_sales_fixture, download_bytes};
use crate::support::auth::{admin_token, operator_token};
use crate::support::pdf::pdf_text;

#[laravel::test]
async fn requires_authentication_for_invoice_reports(app: Application) {
    let id = Uuid::new_v4();
    app.get(&format!("/api/reports/invoices/{id}/pdf"))
        .await
        .assert_unauthorized();
    app.get("/api/reports/invoices/pdf").await.assert_unauthorized();
}

#[laravel::test]
async fn generates_invoice_pdf_with_invoice_content(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let mut payload = crate::invoices::create_invoice_payload(&fixture, "CASH", 2.0, 10.0);
    payload["notes"] = json!("Nota especial de prueba");
    let response = app.post("/api/invoices").token(admin_token()).json(payload).await;
    response.assert_created();
    let invoice = response.json();
    let id = invoice["id"].as_str().expect("invoice id").to_owned();
    let invoice_number = invoice["invoiceNumber"].as_str().expect("invoice number").to_owned();

    app.get(&format!("/api/reports/invoices/{id}/pdf"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_download(&format!("nota-{id}.pdf"))
        .assert_header("content-type", "application/pdf");

    let download = invoices_report_controller::get_invoice_pdf(Authenticated(admin_jwt()), Params(id.clone()))
        .await
        .expect("invoice pdf");
    let bytes = download_bytes(download).await;
    assert!(bytes.starts_with(b"%PDF-1."));
    let text = pdf_text(&bytes);
    assert!(text.contains(&invoice_number));
    assert!(text.contains(&fixture.customer_rif));
    assert!(text.contains(&fixture.product_code));
    assert!(text.contains("Nota especial de prueba"));
    assert!(text.contains("DETALLE DE LA NOTA"));
}

#[laravel::test]
async fn handles_invalid_or_missing_invoice_pdf(app: Application) {
    app.get(&format!("/api/reports/invoices/{}/pdf", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/reports/invoices/not-a-uuid/pdf")
        .token(operator_token())
        .await
        .assert_bad_request();
    assert!(
        invoices_report_controller::get_invoice_pdf(Authenticated(admin_jwt()), Params(Uuid::new_v4().to_string()),)
            .await
            .is_err()
    );
}

#[laravel::test]
async fn generates_simple_and_detailed_invoices_report_pdf(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let invoice_number = invoice["invoiceNumber"].as_str().expect("invoice number").to_owned();

    let url = format!(
        "/api/reports/invoices/pdf?mode=detailed&dateFrom=2020-01-01&dateTo=2099-12-31&customerId={}",
        fixture.customer_id
    );
    let response = app.get(&url).token(admin_token()).await;
    response.assert_ok().assert_header("content-type", "application/pdf");
    assert!(
        response
            .header("content-disposition")
            .is_some_and(|value| value.contains("reporte-facturas-"))
    );

    let detailed = invoices_report_controller::get_invoices_report_pdf(
        Authenticated(admin_jwt()),
        Query(InvoicesReportPdfQuery {
            date_from: Some("2020-01-01".into()),
            date_to: Some("2099-12-31".into()),
            customer_id: Some(fixture.customer_id),
            status: None,
            product_id: None,
            category_id: None,
            mode: Some("detailed".into()),
        }),
    )
    .await
    .expect("detailed report");
    let detailed_bytes = download_bytes(detailed).await;
    assert!(detailed_bytes.starts_with(b"%PDF-1."));
    let detailed_text = pdf_text(&detailed_bytes);
    assert!(detailed_text.contains("Reporte de Facturas"));
    assert!(detailed_text.contains(&invoice_number));
    assert!(detailed_text.contains("Customer"));
    assert!(detailed_text.contains("Detallado"));
    assert!(detailed_text.contains("CREDITO"));

    let simple = invoices_report_controller::get_invoices_report_pdf(
        Authenticated(admin_jwt()),
        Query(InvoicesReportPdfQuery {
            date_from: Some("2020-01-01".into()),
            date_to: Some("2099-12-31".into()),
            customer_id: Some(fixture.customer_id),
            status: None,
            product_id: None,
            category_id: None,
            mode: Some("simple".into()),
        }),
    )
    .await
    .expect("simple report");
    let simple_text = pdf_text(&download_bytes(simple).await);
    assert!(simple_text.contains("Simple"));
    assert!(simple_text.contains(&invoice_number));
}
