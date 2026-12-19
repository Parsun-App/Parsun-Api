use laravel::auth::Authenticated;
use laravel::routing::Params;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::infrastructure::web::{create_customer, create_warehouse, login_customer, portal_fixture};
use crate::support::auth::admin_token;

#[laravel::test]
async fn document_report_endpoints_require_portal_customer(app: Application) {
    let id = Uuid::new_v4();
    app.get(&format!("/api/portal/orders/{id}/pdf"))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/portal/quotes/{id}/pdf"))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/portal/invoices/{id}/pdf"))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/portal/orders/{id}/pdf"))
        .token(admin_token())
        .await
        .assert_forbidden();
    app.get(&format!("/api/portal/quotes/{id}/pdf"))
        .token(admin_token())
        .await
        .assert_forbidden();
    app.get(&format!("/api/portal/invoices/{id}/pdf"))
        .token(admin_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn downloads_own_order_quote_and_invoice_pdfs(app: Application) {
    let fixture = portal_fixture(&app, "PortalDocs").await;

    let order = app
        .post("/api/portal/orders")
        .token(fixture.token.clone())
        .json(json!({
            "notes": "Orden PDF",
            "lines": [{ "productId": fixture.product, "quantity": 1.0, "unitPrice": 100.0 }]
        }))
        .await;
    order.assert_created();
    let order_id = order.json()["id"].as_str().unwrap().to_owned();

    let quote = app
        .post("/api/portal/quotes")
        .token(fixture.token.clone())
        .json(json!({
            "expiryDate": "2027-01-15",
            "notes": "Presupuesto PDF",
            "lines": [{ "productId": fixture.product, "quantity": 1.0, "unitPrice": 100.0 }]
        }))
        .await;
    quote.assert_created();
    let quote_id = quote.json()["id"].as_str().unwrap().to_owned();

    let urls = [
        (
            format!("/api/portal/orders/{order_id}/pdf"),
            format!("pedido-{order_id}.pdf"),
        ),
        (
            format!("/api/portal/quotes/{quote_id}/pdf"),
            format!("presupuesto-{quote_id}.pdf"),
        ),
        (
            format!("/api/portal/invoices/{}/pdf", fixture.invoice),
            format!("factura-{}.pdf", fixture.invoice),
        ),
    ];
    for (url, expected_file) in &urls {
        let response = app
            .get(url)
            .header("accept-language", "en")
            .token(fixture.token.clone())
            .await;
        response
            .assert_ok()
            .assert_header_contains("content-type", "application/pdf")
            .assert_download(expected_file);
        assert!(response.text().starts_with("%PDF-"));
    }

    let jwt = || app::shared::infrastructure::security::JwtUser {
        id: fixture.customer,
        email: String::new(),
        role: "PORTAL_CUSTOMER".into(),
    };
    let order_download = app::shared::infrastructure::i18n::with_locale("en".to_owned(), async {
        app::features::portal::reporting::infrastructure::web::portal_document_report_controller::download_order_pdf(
            Authenticated(jwt()),
            Params(order_id.clone()),
        )
        .await
    })
    .await
    .expect("order pdf");
    let quote_download = app::shared::infrastructure::i18n::with_locale("en".to_owned(), async {
        app::features::portal::reporting::infrastructure::web::portal_document_report_controller::download_quote_pdf(
            Authenticated(jwt()),
            Params(quote_id.clone()),
        )
        .await
    })
    .await
    .expect("quote pdf");
    let invoice_download = app::shared::infrastructure::i18n::with_locale("en".to_owned(), async {
        app::features::portal::reporting::infrastructure::web::portal_document_report_controller::download_invoice_pdf(
            Authenticated(jwt()),
            Params(fixture.invoice.to_string()),
        )
        .await
    })
    .await
    .expect("invoice pdf");
    for (download, expected) in [
        (order_download, "DATOS DEL CLIENTE"),
        (quote_download, "DETALLE DEL PRESUPUESTO"),
        (invoice_download, "DETALLE DE LA NOTA"),
    ] {
        let bytes = download_bytes(download).await;
        assert!(
            crate::support::pdf::pdf_text(&bytes).contains(expected),
            "expected Spanish report text: {expected}"
        );
    }

    app.get(&format!("/api/portal/orders/{}/pdf", Uuid::new_v4()))
        .token(fixture.token.clone())
        .await
        .assert_not_found();
    app.get("/api/portal/orders/not-a-uuid/pdf")
        .token(fixture.token.clone())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn forbids_downloading_another_customers_document_pdfs(app: Application) {
    let fixture = portal_fixture(&app, "PortalDocsOwner").await;
    let order = app
        .post("/api/portal/orders")
        .token(fixture.token.clone())
        .json(json!({
            "lines": [{ "productId": fixture.product, "quantity": 1.0, "unitPrice": 100.0 }]
        }))
        .await;
    order.assert_created();
    let order_id = order.json()["id"].as_str().unwrap().to_owned();
    let quote = app
        .post("/api/portal/quotes")
        .token(fixture.token.clone())
        .json(json!({
            "lines": [{ "productId": fixture.product, "quantity": 1.0, "unitPrice": 100.0 }]
        }))
        .await;
    quote.assert_created();
    let quote_id = quote.json()["id"].as_str().unwrap().to_owned();

    let warehouse = create_warehouse(&app, "PortalDocsOther").await;
    let (_other, other_rif) = create_customer(&app, "PortalDocsOtherCustomer", true, &[warehouse]).await;
    let session = login_customer(&app, &other_rif).await;
    let other_token = session["accessToken"].as_str().unwrap().to_owned();

    for url in [
        format!("/api/portal/orders/{order_id}/pdf"),
        format!("/api/portal/quotes/{quote_id}/pdf"),
        format!("/api/portal/invoices/{}/pdf", fixture.invoice),
    ] {
        app.get(&url).token(other_token.clone()).await.assert_forbidden();
    }
}

async fn download_bytes(download: laravel::http::Download) -> Vec<u8> {
    use laravel::http::IntoResponse;
    let response = download.into_response().into_http();
    laravel::axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body")
        .to_vec()
}
