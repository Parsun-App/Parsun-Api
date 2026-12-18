use app::features::platform::auth::authorization::domain::services::permission_catalog::all_permissions;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, admin_token, operator_token, token_for};

#[laravel::test]
async fn requires_authentication_for_current_access(app: Application) {
    app.get("/api/auth/access").await.assert_unauthorized();
}

#[laravel::test]
async fn returns_all_permissions_for_system_administrator(app: Application) {
    let expected = all_permissions();
    app.get("/api/auth/access")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("roleId", "d74ac67a-3929-3101-b622-e5d901ee1d6e")
        .assert_json_path("roleName", "System administrator")
        .assert_json_path("departmentId", "039202ac-5005-397d-9d7f-3738bf175d13")
        .assert_json_path("systemAdministrator", true)
        .assert_json_path("permissions", expected.clone())
        .assert_json_count_at("permissions", expected.len());
}

#[laravel::test]
async fn returns_stored_permissions_for_operator(app: Application) {
    app.get("/api/auth/access")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "roleId": "19d7455a-2972-3fa1-9e65-bb41a3c313af",
            "roleName": "Operator",
            "departmentId": "8da2543a-f781-3c76-a02d-eb5ee12fe7cd",
            "systemAdministrator": false,
            "permissions": ["CONTACTS_CUSTOMERS_VIEW_DETAIL", "CONTACTS_CUSTOMERS_VIEW_LIST", "FINANCE_TREASURY_PAYABLES_ADVANCE", "FINANCE_TREASURY_PAYABLES_APPROVE_PAYMENT", "FINANCE_TREASURY_PAYABLES_PARTIAL_PAYMENT", "FINANCE_TREASURY_PAYABLES_PAY_ALL", "FINANCE_TREASURY_PAYABLES_PAY_DIRECT", "FINANCE_TREASURY_PAYABLES_PAY_WITH_VALIDATION", "FINANCE_TREASURY_PAYABLES_REFUND", "FINANCE_TREASURY_PAYABLES_REJECT_PAYMENT", "FINANCE_TREASURY_PAYABLES_VIEW_DEBT", "FINANCE_TREASURY_PAYABLES_VIEW_LIST", "FINANCE_TREASURY_PAYMENT_METHODS_VIEW_DETAIL", "FINANCE_TREASURY_PAYMENT_METHODS_VIEW_LIST", "FINANCE_TREASURY_RECEIVABLES_PARTIAL_PAYMENT", "FINANCE_TREASURY_RECEIVABLES_PAY_ALL", "FINANCE_TREASURY_RECEIVABLES_PAY_DIRECT", "FINANCE_TREASURY_RECEIVABLES_PAY_WITH_VALIDATION", "FINANCE_TREASURY_RECEIVABLES_VIEW_DEBT", "FINANCE_TREASURY_RECEIVABLES_VIEW_LIST", "SALES_ORDERS_VIEW_DETAIL", "SALES_ORDERS_VIEW_LIST", "SALES_QUOTES_VIEW_DETAIL", "SALES_QUOTES_VIEW_LIST"]
        }));
}

#[laravel::test]
async fn returns_not_found_for_missing_user(app: Application) {
    let token = token_for(Uuid::new_v4(), "ghost@example.com", "OPERATOR");
    app.get("/api/auth/access")
        .token(token)
        .await
        .assert_not_found()
        .assert_json_path("message", "No se encontró el usuario");
}

#[laravel::test]
async fn admin_access_uses_seeded_admin_id(app: Application) {
    app.get("/api/auth/access")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("roleId", "d74ac67a-3929-3101-b622-e5d901ee1d6e");
    assert!(!admin_id().is_nil());
}
