use std::collections::HashSet;

use app::features::platform::auth::authorization::application::exceptions::AccessError;
use app::features::platform::auth::authorization::application::services::access_service::{self, AccessContext};
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, operator_id};

const SYSTEM_ADMIN_ROLE_ID: &str = "d74ac67a-3929-3101-b622-e5d901ee1d6e";
const OPERATOR_ROLE_ID: &str = "19d7455a-2972-3fa1-9e65-bb41a3c313af";
const ADMINISTRATION_DEPARTMENT_ID: &str = "039202ac-5005-397d-9d7f-3738bf175d13";
const SALES_DEPARTMENT_ID: &str = "8da2543a-f781-3c76-a02d-eb5ee12fe7cd";

fn uuid(raw: &str) -> Uuid {
    Uuid::parse_str(raw).expect("uuid")
}

#[laravel::test]
async fn resolves_system_administrator_with_all_permissions(_app: Application) {
    let context = access_service::resolve(admin_id()).await.expect("resolved");

    assert_eq!(context.role_id, uuid(SYSTEM_ADMIN_ROLE_ID));
    assert_eq!(context.role_name, "System administrator");
    assert_eq!(context.department_id, Some(uuid(ADMINISTRATION_DEPARTMENT_ID)));
    assert!(context.system_administrator);
    assert!(context.permissions.contains("USERS_CREATE"));
    assert!(context.permissions.contains("SYSTEM_TOGGLE_ACTIVE"));
    assert_eq!(
        context.permissions.len(),
        access_service::role_codes(uuid(SYSTEM_ADMIN_ROLE_ID), true)
            .await
            .expect("codes")
            .len()
    );
}

#[laravel::test]
async fn resolves_operator_with_seeded_permissions(_app: Application) {
    let context = access_service::resolve(operator_id()).await.expect("resolved");

    assert_eq!(context.role_id, uuid(OPERATOR_ROLE_ID));
    assert_eq!(context.role_name, "Operator");
    assert_eq!(context.department_id, Some(uuid(SALES_DEPARTMENT_ID)));
    assert!(!context.system_administrator);
    assert_eq!(context.permissions.len(), 24);
    assert!(context.permissions.contains("SALES_QUOTES_VIEW_LIST"));
    assert!(context.permissions.contains("SALES_ORDERS_VIEW_DETAIL"));
    assert!(context.permissions.contains("CONTACTS_CUSTOMERS_VIEW_LIST"));
    assert!(context.permissions.contains("FINANCE_TREASURY_RECEIVABLES_PAY_ALL"));
    assert!(!context.permissions.contains("SALES_INVOICES_INVOICES_VIEW_LIST"));
    assert_eq!(
        access_service::role_codes(uuid(OPERATOR_ROLE_ID), false)
            .await
            .expect("codes")
            .len(),
        24
    );
}

#[laravel::test]
async fn resolve_rejects_unknown_or_inactive_users(_app: Application) {
    let error = access_service::resolve(Uuid::new_v4()).await.expect_err("unknown");
    assert!(matches!(error, AccessError::Forbidden(_)));

    let error = access_service::resolve(admin_id()).await;
    assert!(error.is_ok());

    let inactive_id = Uuid::new_v4();
    laravel::db::query!("UPDATE users SET active = false WHERE id = {inactive_id}")
        .update()
        .await
        .expect("noop");
    let error = access_service::resolve(inactive_id).await.expect_err("missing user");
    assert!(matches!(error, AccessError::Forbidden(_)));
}

#[laravel::test]
async fn require_permission_and_code_enforce_actor_grants(_app: Application) {
    access_service::require_permission(admin_id(), "USERS", "CREATE")
        .await
        .expect("admin allowed");
    access_service::require_code(admin_id(), "USERS_CREATE")
        .await
        .expect("admin code allowed");

    let error = access_service::require_permission(operator_id(), "USERS", "CREATE")
        .await
        .expect_err("operator forbidden");
    assert!(matches!(error, AccessError::Forbidden(message) if message.contains("USERS_CREATE")));

    let error = access_service::require_active_toggle(operator_id())
        .await
        .expect_err("operator forbidden");
    assert!(matches!(error, AccessError::Forbidden(_)));
    access_service::require_active_toggle(admin_id())
        .await
        .expect("admin allowed");
}

#[laravel::test]
async fn lock_administration_is_idempotent(_app: Application) {
    access_service::lock_administration().await.expect("first");
    access_service::lock_administration().await.expect("second");
}

#[laravel::test]
async fn role_snapshot_returns_role_or_none(_app: Application) {
    let snapshot = access_service::role_snapshot(uuid(SYSTEM_ADMIN_ROLE_ID))
        .await
        .expect("snapshot")
        .expect("role");
    assert_eq!(snapshot.name, "System administrator");
    assert!(snapshot.system_administrator());
    assert!(snapshot.active);

    assert!(
        access_service::role_snapshot(Uuid::new_v4())
            .await
            .expect("query")
            .is_none()
    );
}

#[laravel::test]
async fn delegable_role_protects_system_administrator_from_non_admin(_app: Application) {
    let snapshot = access_service::role_snapshot(uuid(SYSTEM_ADMIN_ROLE_ID))
        .await
        .expect("snapshot")
        .expect("role");

    access_service::delegable_role(admin_id(), &snapshot)
        .await
        .expect("admin can delegate");

    let error = access_service::delegable_role(operator_id(), &snapshot)
        .await
        .expect_err("operator cannot delegate");
    assert!(matches!(error, AccessError::Forbidden(_)));
}

#[test]
fn delegable_codes_rejects_codes_actor_does_not_have() {
    let actor = AccessContext {
        role_id: Uuid::new_v4(),
        role_name: "Limited".into(),
        department_id: Some(Uuid::new_v4()),
        system_administrator: false,
        permissions: HashSet::from(["USERS_VIEW_LIST".to_owned()]),
    };

    access_service::delegable_codes(&actor, &["USERS_VIEW_LIST".to_owned()]).expect("allowed");
    let error = access_service::delegable_codes(&actor, &["USERS_CREATE".to_owned()]).expect_err("forbidden");
    assert!(matches!(error, AccessError::Forbidden(_)));
}

#[laravel::test]
async fn validate_assignment_checks_role_department_and_actor_scope(_app: Application) {
    let role = access_service::validate_assignment(admin_id(), uuid(OPERATOR_ROLE_ID), Some(uuid(SALES_DEPARTMENT_ID)))
        .await
        .expect("valid");
    assert_eq!(role.name, "Operator");

    let error = access_service::validate_assignment(admin_id(), Uuid::new_v4(), Some(uuid(SALES_DEPARTMENT_ID)))
        .await
        .expect_err("missing role");
    assert!(matches!(error, AccessError::NotFound(_)));

    let error = access_service::validate_assignment(admin_id(), uuid(OPERATOR_ROLE_ID), Some(Uuid::new_v4()))
        .await
        .expect_err("missing department");
    assert!(matches!(error, AccessError::NotFound(_)));

    let error = access_service::validate_assignment(
        operator_id(),
        uuid(SYSTEM_ADMIN_ROLE_ID),
        Some(uuid(ADMINISTRATION_DEPARTMENT_ID)),
    )
    .await
    .expect_err("operator cannot assign admin");
    assert!(matches!(error, AccessError::Forbidden(_)));
}

#[laravel::test]
async fn validate_department_exists_checks_presence(_app: Application) {
    access_service::validate_department_exists(uuid(ADMINISTRATION_DEPARTMENT_ID))
        .await
        .expect("exists");
    let error = access_service::validate_department_exists(Uuid::new_v4())
        .await
        .expect_err("missing");
    assert!(matches!(error, AccessError::NotFound(_)));
}

#[laravel::test]
async fn authorize_account_mutation_allows_self_service_and_requires_edit_for_others(_app: Application) {
    access_service::authorize_account_mutation(operator_id(), operator_id(), true)
        .await
        .expect("self service");

    let error = access_service::authorize_account_mutation(operator_id(), admin_id(), false)
        .await
        .expect_err("forbidden");
    assert!(matches!(error, AccessError::Forbidden(_)));

    access_service::authorize_account_mutation(admin_id(), operator_id(), false)
        .await
        .expect("admin can edit operator");

    let error = access_service::authorize_account_mutation(admin_id(), Uuid::new_v4(), false)
        .await
        .expect_err("missing user");
    assert!(matches!(error, AccessError::NotFound(_)));
}

#[laravel::test]
async fn protect_administrator_allows_when_another_admin_remains(_app: Application) {
    access_service::protect_administrator(admin_id(), admin_id(), None, false)
        .await
        .expect("another admin remains");

    let error = access_service::protect_administrator(operator_id(), admin_id(), None, false)
        .await
        .expect_err("operator cannot touch admin");
    assert!(matches!(error, AccessError::Forbidden(_)));

    access_service::protect_administrator(admin_id(), Uuid::new_v4(), None, false)
        .await
        .expect("missing target is ignored");
}

#[test]
fn permission_exists_matches_registry() {
    assert!(access_service::permission_exists("USERS", "CREATE"));
    assert!(!access_service::permission_exists("USERS", "TELEPORT"));
    assert!(!access_service::permission_exists("UNKNOWN", "VIEW_LIST"));
}
