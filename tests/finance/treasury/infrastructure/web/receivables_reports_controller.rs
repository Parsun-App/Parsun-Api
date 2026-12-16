use laravel::testing::prelude::*;

use crate::support::auth::{admin_token, operator_token};
use crate::treasury::infrastructure::web::{add_stock, create_customer, create_product, create_warehouse};

#[laravel::test]
async fn requires_authentication_for_receivables_pdfs(app: Application) {
    app.get("/api/reports/finance/accounts-receivable/pdf")
        .await
        .assert_unauthorized();
    app.get("/api/reports/finance/collections/pdf")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn generates_accounts_receivable_and_collections_pdfs(app: Application) {
    let warehouse = create_warehouse(&app, "RptRec").await;
    let product = create_product(&app, "RptRecProduct").await;
    add_stock(&app, warehouse, product, 5.0).await;
    let (customer, _) = create_customer(&app, "RptRecCustomer", false, warehouse).await;

    for token in [operator_token(), admin_token()] {
        let receivable = app
            .get(&format!(
                "/api/reports/finance/accounts-receivable/pdf?customerId={customer}&dateFrom=2026-01-01&dateTo=2026-12-31"
            ))
            .token(token.clone())
            .await;
        receivable
            .assert_ok()
            .assert_header_contains("content-type", "application/pdf");
        assert!(receivable.text().starts_with("%PDF-"));

        let collections = app.get("/api/reports/finance/collections/pdf").token(token).await;
        collections
            .assert_ok()
            .assert_header_contains("content-type", "application/pdf");
        assert!(collections.text().starts_with("%PDF-"));
    }
}
