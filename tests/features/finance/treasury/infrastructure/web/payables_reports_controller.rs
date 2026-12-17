use laravel::testing::prelude::*;

use crate::support::auth::{admin_token, operator_token};

#[laravel::test]
async fn requires_authentication_for_accounts_payable_pdf(app: Application) {
    app.get("/api/reports/finance/accounts-payable/pdf")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn generates_accounts_payable_pdf(app: Application) {
    for token in [operator_token(), admin_token()] {
        let response = app
            .get("/api/reports/finance/accounts-payable/pdf?overdueOnly=true")
            .token(token)
            .await;
        response
            .assert_ok()
            .assert_header_contains("content-type", "application/pdf");
        assert!(response.text().starts_with("%PDF-"));
    }
}
