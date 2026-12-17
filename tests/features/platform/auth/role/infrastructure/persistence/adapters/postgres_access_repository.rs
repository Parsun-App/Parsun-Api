use app::features::platform::auth::role::domain::entity::role::Role;
use app::features::platform::auth::role::domain::repository::access_repository::RoleRepository;
use app::features::platform::auth::role::infrastructure::persistence::adapters::postgres_access_repository::PostgresAccessRepository;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::fixtures::unique_name;

const SYSTEM_ADMIN_ROLE_ID: &str = "d74ac67a-3929-3101-b622-e5d901ee1d6e";
const OPERATOR_ROLE_ID: &str = "19d7455a-2972-3fa1-9e65-bb41a3c313af";

#[laravel::test]
async fn loads_roles_and_excludes_system_role_from_editable_list(_app: Application) {
    let repository = PostgresAccessRepository::new();

    let roles = repository.roles().await.expect("roles");
    assert!(roles.iter().any(|role| role.name() == "System administrator"));
    assert!(roles.iter().any(|role| role.name() == "Operator"));

    let admin = repository
        .role(Uuid::parse_str(SYSTEM_ADMIN_ROLE_ID).expect("uuid"))
        .await
        .expect("query")
        .expect("role");
    assert!(admin.system_administrator());
    assert!(admin.codes().contains(&"USERS_CREATE".to_owned()));

    let operator = repository
        .role(Uuid::parse_str(OPERATOR_ROLE_ID).expect("uuid"))
        .await
        .expect("query")
        .expect("role");
    assert!(!operator.system_administrator());
    assert_eq!(operator.codes().len(), 24);
    assert!(operator.codes().contains(&"SALES_QUOTES_VIEW_LIST".to_owned()));

    assert!(
        repository
            .editable_roles()
            .await
            .expect("editable")
            .iter()
            .all(|role| !role.system_administrator())
    );
    assert!(repository.role(Uuid::new_v4()).await.expect("query").is_none());
}

#[laravel::test]
async fn saves_updates_permissions_and_deletes_role(_app: Application) {
    let repository = PostgresAccessRepository::new();
    let name = unique_name("Adapter Role");
    let role = Role::new(
        Uuid::new_v4(),
        &name,
        Some("Original".into()),
        true,
        0,
        None,
        vec!["USERS_VIEW_LIST".into(), "USERS_CREATE".into()],
    )
    .expect("role");

    repository.save_role(&role, true).await.expect("created");

    let stored = repository.role(role.id()).await.expect("query").expect("persisted");
    assert_eq!(stored.name(), name);
    assert_eq!(stored.version(), 0);
    assert_eq!(stored.codes().len(), 2);

    let updated = Role::reconstitute(
        role.id(),
        unique_name("Adapter Role Updated"),
        Some("Changed".into()),
        false,
        0,
        None,
        vec!["ROLES_VIEW_LIST".into()],
    );
    repository.save_role(&updated, false).await.expect("updated");
    let stored = repository.role(role.id()).await.expect("query").expect("persisted");
    assert_eq!(stored.version(), 1);
    assert!(!stored.active());
    assert_eq!(stored.codes(), &["ROLES_VIEW_LIST".to_owned()]);

    let stale = Role::reconstitute(role.id(), "Stale".into(), None, true, 0, None, vec![]);
    let error = repository.save_role(&stale, false).await.expect_err("stale");
    assert!(error.contains("Record changed"));

    assert!(!repository.role_referenced(role.id()).await.expect("query"));
    repository.delete_role(role.id()).await.expect("deleted");
    assert!(repository.role(role.id()).await.expect("query").is_none());
}

#[laravel::test]
async fn detects_referenced_roles(_app: Application) {
    let repository = PostgresAccessRepository::new();
    assert!(
        repository
            .role_referenced(Uuid::parse_str(OPERATOR_ROLE_ID).expect("uuid"))
            .await
            .expect("query")
    );
    assert!(!repository.role_referenced(Uuid::new_v4()).await.expect("query"));
}
