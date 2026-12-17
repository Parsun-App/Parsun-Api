use app::features::platform::auth::department::domain::entity::department::Department;
use app::features::platform::auth::department::domain::repository::access_repository::DepartmentRepository;
use app::features::platform::auth::department::infrastructure::persistence::adapters::postgres_access_repository::PostgresAccessRepository;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::fixtures::unique_name;

const ADMINISTRATION_DEPARTMENT_ID: &str = "039202ac-5005-397d-9d7f-3738bf175d13";

#[laravel::test]
async fn saves_reads_updates_and_deletes_department(_app: Application) {
    let repository = PostgresAccessRepository::new();
    let name = unique_name("Adapter Department");
    let department = Department::new(Uuid::new_v4(), &name, Some("Original"), true, 0).expect("department");

    repository.save_department(&department, true).await.expect("created");

    let found = repository
        .department(department.id())
        .await
        .expect("query")
        .expect("persisted");
    assert_eq!(found.name(), name);
    assert_eq!(found.version(), 0);
    assert!(
        repository
            .departments()
            .await
            .expect("list")
            .iter()
            .any(|item| item.id() == department.id())
    );

    let updated = Department::reconstitute(
        department.id(),
        unique_name("Adapter Updated"),
        Some("Changed".into()),
        false,
        0,
    );
    repository.save_department(&updated, false).await.expect("updated");
    let stored = repository
        .department(department.id())
        .await
        .expect("query")
        .expect("persisted");
    assert_eq!(stored.version(), 1);
    assert!(!stored.active());
    assert_eq!(stored.description(), Some("Changed"));

    let stale = Department::reconstitute(department.id(), "Stale".into(), None, true, 0);
    let error = repository.save_department(&stale, false).await.expect_err("stale");
    assert!(error.contains("Record changed"));

    repository.delete_department(department.id()).await.expect("deleted");
    assert!(repository.department(department.id()).await.expect("query").is_none());
}

#[laravel::test]
async fn detects_whether_department_is_referenced(_app: Application) {
    let repository = PostgresAccessRepository::new();
    let referenced = Uuid::parse_str(ADMINISTRATION_DEPARTMENT_ID).expect("uuid");

    assert!(repository.department_referenced(referenced).await.expect("query"));

    let free = Department::new(Uuid::new_v4(), &unique_name("Free Department"), None, true, 0).expect("department");
    repository.save_department(&free, true).await.expect("created");
    assert!(!repository.department_referenced(free.id()).await.expect("query"));
}
