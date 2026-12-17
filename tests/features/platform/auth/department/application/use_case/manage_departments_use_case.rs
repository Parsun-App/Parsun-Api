use std::sync::Mutex;

use app::features::platform::auth::authorization::application::exceptions::AccessError;
use app::features::platform::auth::department::application::use_case::manage_departments_use_case::{
    DepartmentRequest, delete, find, list, options, save,
};
use app::features::platform::auth::department::domain::entity::department::Department;
use app::features::platform::auth::department::domain::repository::access_repository::DepartmentRepository;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, operator_id};

#[derive(Default)]
struct FakeDepartmentRepository {
    departments: Mutex<Vec<Department>>,
    referenced: Mutex<Vec<Uuid>>,
}

impl FakeDepartmentRepository {
    fn with(departments: Vec<Department>) -> Self {
        Self {
            departments: Mutex::new(departments),
            referenced: Mutex::new(Vec::new()),
        }
    }

    fn mark_referenced(&self, id: Uuid) {
        self.referenced.lock().expect("lock").push(id);
    }

    fn stored(&self) -> Vec<Department> {
        self.departments.lock().expect("lock").clone()
    }
}

impl DepartmentRepository for FakeDepartmentRepository {
    async fn departments(&self) -> laravel::Result<Vec<Department>> {
        Ok(self.stored())
    }

    async fn department(&self, id: Uuid) -> laravel::Result<Option<Department>> {
        Ok(self.stored().into_iter().find(|department| department.id() == id))
    }

    async fn save_department(&self, department: &Department, create: bool) -> Result<(), String> {
        let mut departments = self.departments.lock().expect("lock");
        if create {
            departments.push(department.clone());
            return Ok(());
        }
        let Some(index) = departments.iter().position(|stored| stored.id() == department.id()) else {
            return Err("not found".into());
        };
        if departments[index].version() != department.version() {
            return Err("Record changed; reload and retry".into());
        }
        departments[index] = Department::reconstitute(
            department.id(),
            department.name().to_owned(),
            department.description().map(str::to_owned),
            department.active(),
            department.version() + 1,
        );
        Ok(())
    }

    async fn delete_department(&self, id: Uuid) -> laravel::Result<()> {
        self.departments
            .lock()
            .expect("lock")
            .retain(|department| department.id() != id);
        Ok(())
    }

    async fn department_referenced(&self, id: Uuid) -> laravel::Result<bool> {
        Ok(self.referenced.lock().expect("lock").contains(&id))
    }
}

fn department(name: &str) -> Department {
    Department::new(Uuid::new_v4(), name, Some("Description"), true, 0).expect("department")
}

#[laravel::test]
async fn list_filters_unreferenced_departments_for_delete_action(_app: Application) {
    let free = department("Free");
    let used = department("Used");
    let free_id = free.id();
    let used_id = used.id();
    let repository = FakeDepartmentRepository::with(vec![free, used]);
    repository.mark_referenced(used_id);

    let all = list(&repository, admin_id(), None).await.expect("all");
    assert_eq!(all.len(), 2);

    let candidates = list(&repository, admin_id(), Some("DELETE"))
        .await
        .expect("delete list");
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].id(), free_id);
    assert!(candidates.iter().all(|department| department.id() != used_id));
}

#[laravel::test]
async fn list_and_options_require_permission(_app: Application) {
    let repository = FakeDepartmentRepository::with(vec![department("Sales")]);

    let error = list(&repository, operator_id(), None).await.expect_err("forbidden");
    assert!(matches!(error, AccessError::Forbidden(_)));

    let error = options(&repository, operator_id()).await.expect_err("forbidden");
    assert!(matches!(error, AccessError::Forbidden(_)));
}

#[laravel::test]
async fn options_only_returns_active_departments_for_admin(_app: Application) {
    let active = department("Active");
    let inactive = Department::new(Uuid::new_v4(), "Inactive", None, false, 0).expect("department");
    let active_id = active.id();
    let repository = FakeDepartmentRepository::with(vec![active, inactive]);

    let result = options(&repository, admin_id()).await.expect("options");
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, active_id);
    assert_eq!(result[0].name, "Active");
}

#[laravel::test]
async fn save_rejects_case_insensitive_duplicate_without_saving(_app: Application) {
    let existing = department("Operations");
    let repository = FakeDepartmentRepository::with(vec![existing]);

    let error = save(
        &repository,
        admin_id(),
        None,
        DepartmentRequest {
            name: Some(" operations ".into()),
            description: None,
            active: Some(true),
            version: None,
        },
    )
    .await
    .expect_err("duplicate");

    assert!(matches!(error, AccessError::Conflict(_)));
    assert_eq!(repository.stored().len(), 1);
}

#[laravel::test]
async fn save_creates_and_trims_department(_app: Application) {
    let repository = FakeDepartmentRepository::new_for_test();

    let created = save(
        &repository,
        admin_id(),
        None,
        DepartmentRequest {
            name: Some("  Support  ".into()),
            description: Some("  Help desk  ".into()),
            active: Some(true),
            version: None,
        },
    )
    .await
    .expect("created");

    assert_eq!(created.name(), "Support");
    assert_eq!(created.description(), Some("Help desk"));
    assert_eq!(created.version(), 0);
    assert_eq!(repository.stored().len(), 1);
}

#[laravel::test]
async fn save_update_requires_version_and_increments_existing(_app: Application) {
    let existing = department("Operations");
    let id = existing.id();
    let repository = FakeDepartmentRepository::with(vec![existing]);

    let error = save(
        &repository,
        admin_id(),
        Some(id),
        DepartmentRequest {
            name: Some("Operations".into()),
            description: None,
            active: Some(true),
            version: None,
        },
    )
    .await
    .expect_err("missing version");
    assert!(matches!(error, AccessError::Validation(_)));

    let updated = save(
        &repository,
        admin_id(),
        Some(id),
        DepartmentRequest {
            name: Some("Operations renamed".into()),
            description: None,
            active: Some(true),
            version: Some(0),
        },
    )
    .await
    .expect("updated");
    assert_eq!(updated.name(), "Operations renamed");
    assert_eq!(updated.version(), 1);
}

#[laravel::test]
async fn save_reports_stale_version_as_conflict(_app: Application) {
    let existing = Department::new(Uuid::new_v4(), "Operations", None, true, 2).expect("department");
    let id = existing.id();
    let repository = FakeDepartmentRepository::with(vec![existing]);

    let error = save(
        &repository,
        admin_id(),
        Some(id),
        DepartmentRequest {
            name: Some("Operations renamed".into()),
            description: None,
            active: Some(true),
            version: Some(1),
        },
    )
    .await
    .expect_err("stale");

    assert!(matches!(error, AccessError::Conflict(_)));
}

#[laravel::test]
async fn save_rejects_missing_department_on_update(_app: Application) {
    let repository = FakeDepartmentRepository::new_for_test();
    let error = save(
        &repository,
        admin_id(),
        Some(Uuid::new_v4()),
        DepartmentRequest {
            name: Some("Missing".into()),
            description: None,
            active: Some(true),
            version: Some(0),
        },
    )
    .await
    .expect_err("missing");

    assert!(matches!(error, AccessError::NotFound(_)));
}

#[laravel::test]
async fn save_rejects_deactivating_referenced_department(_app: Application) {
    let existing = department("Operations");
    let id = existing.id();
    let repository = FakeDepartmentRepository::with(vec![existing]);
    repository.mark_referenced(id);

    let error = save(
        &repository,
        admin_id(),
        Some(id),
        DepartmentRequest {
            name: Some("Operations".into()),
            description: None,
            active: Some(false),
            version: Some(0),
        },
    )
    .await
    .expect_err("referenced");

    assert!(matches!(error, AccessError::Conflict(_)));
    assert_eq!(repository.stored().len(), 1);
}

#[laravel::test]
async fn find_returns_department_or_not_found(_app: Application) {
    let existing = department("Operations");
    let id = existing.id();
    let repository = FakeDepartmentRepository::with(vec![existing]);

    let found = find(&repository, admin_id(), id).await.expect("found");
    assert_eq!(found.id(), id);

    let error = find(&repository, admin_id(), Uuid::new_v4())
        .await
        .expect_err("missing");
    assert!(matches!(error, AccessError::NotFound(_)));
}

#[laravel::test]
async fn delete_rejects_referenced_and_deletes_unreferenced(_app: Application) {
    let used = department("Used");
    let free = department("Free");
    let used_id = used.id();
    let free_id = free.id();
    let repository = FakeDepartmentRepository::with(vec![used, free]);
    repository.mark_referenced(used_id);

    let error = delete(&repository, admin_id(), used_id).await.expect_err("referenced");
    assert!(matches!(error, AccessError::Conflict(_)));
    assert_eq!(repository.stored().len(), 2);

    delete(&repository, admin_id(), free_id).await.expect("deleted");
    let remaining = repository.stored();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id(), used_id);

    let error = delete(&repository, admin_id(), Uuid::new_v4())
        .await
        .expect_err("missing");
    assert!(matches!(error, AccessError::NotFound(_)));
}

impl FakeDepartmentRepository {
    fn new_for_test() -> Self {
        Self::default()
    }
}
