use std::sync::Mutex;

use app::features::platform::auth::authorization::application::exceptions::AccessError;
use app::features::platform::auth::role::application::use_case::manage_roles_use_case::{
    RoleRequest, delete, find, list, options, save,
};
use app::features::platform::auth::role::domain::entity::role::Role;
use app::features::platform::auth::role::domain::repository::access_repository::RoleRepository;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, operator_id};

#[derive(Default)]
struct FakeRoleRepository {
    roles: Mutex<Vec<Role>>,
    referenced: Mutex<Vec<Uuid>>,
}

impl FakeRoleRepository {
    fn with(roles: Vec<Role>) -> Self {
        Self {
            roles: Mutex::new(roles),
            referenced: Mutex::new(Vec::new()),
        }
    }

    fn mark_referenced(&self, id: Uuid) {
        self.referenced.lock().expect("lock").push(id);
    }

    fn stored(&self) -> Vec<Role> {
        self.roles.lock().expect("lock").clone()
    }
}

impl RoleRepository for FakeRoleRepository {
    async fn roles(&self) -> laravel::Result<Vec<Role>> {
        Ok(self.stored())
    }

    async fn editable_roles(&self) -> laravel::Result<Vec<Role>> {
        Ok(self
            .stored()
            .into_iter()
            .filter(|role| !role.system_administrator())
            .collect())
    }

    async fn role(&self, id: Uuid) -> laravel::Result<Option<Role>> {
        Ok(self.stored().into_iter().find(|role| role.id() == id))
    }

    async fn save_role(&self, role: &Role, create: bool) -> Result<(), String> {
        let mut roles = self.roles.lock().expect("lock");
        if create {
            roles.push(role.clone());
            return Ok(());
        }
        let Some(index) = roles.iter().position(|stored| stored.id() == role.id()) else {
            return Err("not found".into());
        };
        if roles[index].version() != role.version() {
            return Err("Record changed; reload and retry".into());
        }
        roles[index] = Role::reconstitute(
            role.id(),
            role.name().to_owned(),
            role.description().map(str::to_owned),
            role.active(),
            role.version() + 1,
            role.system_key().map(str::to_owned),
            role.codes().to_vec(),
        );
        Ok(())
    }

    async fn delete_role(&self, id: Uuid) -> laravel::Result<()> {
        self.roles.lock().expect("lock").retain(|role| role.id() != id);
        Ok(())
    }

    async fn role_referenced(&self, id: Uuid) -> laravel::Result<bool> {
        Ok(self.referenced.lock().expect("lock").contains(&id))
    }
}

fn role(name: &str, active: bool) -> Role {
    Role::new(Uuid::new_v4(), name, Some("Description"), active, 0, None, vec![]).expect("role")
}

fn system_role() -> Role {
    Role::new(
        Uuid::parse_str("d74ac67a-3929-3101-b622-e5d901ee1d6e").expect("uuid"),
        "System administrator",
        None,
        true,
        0,
        Some("SYSTEM_ADMIN".to_owned()),
        vec!["USERS_VIEW_LIST".to_owned()],
    )
    .expect("role")
}

#[laravel::test]
async fn create_rejects_unknown_permission_codes(_app: Application) {
    let repository = FakeRoleRepository::default();
    let error = save(
        &repository,
        admin_id(),
        None,
        RoleRequest {
            name: Some("Sales".into()),
            description: None,
            active: Some(true),
            version: None,
            permissions: Some(vec!["SALES_QUOTES_TELEPORT".into()]),
        },
    )
    .await
    .expect_err("unknown");

    assert!(matches!(error, AccessError::Validation(_)));
    assert!(repository.stored().is_empty());
}

#[laravel::test]
async fn create_rejects_child_permission_without_view_list_root(_app: Application) {
    let repository = FakeRoleRepository::default();
    let error = save(
        &repository,
        admin_id(),
        None,
        RoleRequest {
            name: Some("Sales".into()),
            description: None,
            active: Some(true),
            version: None,
            permissions: Some(vec!["SALES_QUOTES_CREATE".into(), "SALES_QUOTES_EDIT".into()]),
        },
    )
    .await
    .expect_err("missing root");

    assert!(matches!(error, AccessError::Validation(_)));
    assert!(repository.stored().is_empty());
}

#[laravel::test]
async fn create_accepts_supported_codes_and_deduplicates(_app: Application) {
    let repository = FakeRoleRepository::default();
    let created = save(
        &repository,
        admin_id(),
        None,
        RoleRequest {
            name: Some("  Company Viewer  ".into()),
            description: Some("Team".into()),
            active: Some(true),
            version: None,
            permissions: Some(vec![
                "COMPANY_VIEW".into(),
                " COMPANY_EDIT ".into(),
                "COMPANY_VIEW".into(),
            ]),
        },
    )
    .await
    .expect("created");

    assert_eq!(created.name(), "Company Viewer");
    assert_eq!(created.version(), 0);
    assert_eq!(created.codes(), &["COMPANY_VIEW".to_owned(), "COMPANY_EDIT".to_owned()]);
    assert_eq!(repository.stored().len(), 1);
}

#[laravel::test]
async fn create_rejects_case_insensitive_duplicate_name(_app: Application) {
    let repository = FakeRoleRepository::with(vec![role("Finance", true)]);
    let error = save(
        &repository,
        admin_id(),
        None,
        RoleRequest {
            name: Some(" finance ".into()),
            description: None,
            active: Some(true),
            version: None,
            permissions: None,
        },
    )
    .await
    .expect_err("duplicate");

    assert!(matches!(error, AccessError::Conflict(_)));
    assert_eq!(repository.stored().len(), 1);
}

#[laravel::test]
async fn update_protects_system_role(_app: Application) {
    let protected = system_role();
    let id = protected.id();
    let repository = FakeRoleRepository::with(vec![protected]);

    let error = save(
        &repository,
        admin_id(),
        Some(id),
        RoleRequest {
            name: Some("Changed".into()),
            description: None,
            active: Some(true),
            version: Some(0),
            permissions: None,
        },
    )
    .await
    .expect_err("protected");

    assert!(matches!(error, AccessError::Conflict(_)));
}

#[laravel::test]
async fn update_requires_version_and_updates_role(_app: Application) {
    let existing = role("Finance", true);
    let id = existing.id();
    let repository = FakeRoleRepository::with(vec![existing]);

    let error = save(
        &repository,
        admin_id(),
        Some(id),
        RoleRequest {
            name: Some("Finance".into()),
            description: None,
            active: Some(true),
            version: None,
            permissions: None,
        },
    )
    .await
    .expect_err("missing version");
    assert!(matches!(error, AccessError::Validation(_)));

    let updated = save(
        &repository,
        admin_id(),
        Some(id),
        RoleRequest {
            name: Some("Finance updated".into()),
            description: None,
            active: Some(false),
            version: Some(0),
            permissions: Some(vec!["COMPANY_VIEW".into()]),
        },
    )
    .await
    .expect("updated");

    assert_eq!(updated.name(), "Finance updated");
    assert!(!updated.active());
    assert_eq!(updated.version(), 1);
    assert_eq!(updated.codes(), &["COMPANY_VIEW".to_owned()]);
}

#[laravel::test]
async fn update_reports_stale_version_and_missing_role(_app: Application) {
    let existing = Role::new(Uuid::new_v4(), "Finance", None, true, 2, None, vec![]).expect("role");
    let id = existing.id();
    let repository = FakeRoleRepository::with(vec![existing]);

    let error = save(
        &repository,
        admin_id(),
        Some(id),
        RoleRequest {
            name: Some("Finance".into()),
            description: None,
            active: Some(true),
            version: Some(1),
            permissions: None,
        },
    )
    .await
    .expect_err("stale");
    assert!(matches!(error, AccessError::Conflict(_)));

    let error = save(
        &repository,
        admin_id(),
        Some(Uuid::new_v4()),
        RoleRequest {
            name: Some("Missing".into()),
            description: None,
            active: Some(true),
            version: Some(0),
            permissions: None,
        },
    )
    .await
    .expect_err("missing");
    assert!(matches!(error, AccessError::NotFound(_)));
}

#[laravel::test]
async fn update_rejects_deactivating_referenced_role(_app: Application) {
    let existing = role("Finance", true);
    let id = existing.id();
    let repository = FakeRoleRepository::with(vec![existing]);
    repository.mark_referenced(id);

    let error = save(
        &repository,
        admin_id(),
        Some(id),
        RoleRequest {
            name: Some("Finance".into()),
            description: None,
            active: Some(false),
            version: Some(0),
            permissions: None,
        },
    )
    .await
    .expect_err("referenced");

    assert!(matches!(error, AccessError::Conflict(_)));
}

#[laravel::test]
async fn delete_protects_system_and_referenced_roles_and_deletes_free_role(_app: Application) {
    let protected = system_role();
    let used = role("Used", true);
    let free = role("Free", true);
    let protected_id = protected.id();
    let used_id = used.id();
    let free_id = free.id();
    let repository = FakeRoleRepository::with(vec![protected, used, free]);
    repository.mark_referenced(used_id);

    let error = delete(&repository, admin_id(), protected_id)
        .await
        .expect_err("protected");
    assert!(matches!(error, AccessError::Conflict(_)));

    let error = delete(&repository, admin_id(), used_id).await.expect_err("referenced");
    assert!(matches!(error, AccessError::Conflict(_)));

    delete(&repository, admin_id(), free_id).await.expect("deleted");
    assert_eq!(repository.stored().len(), 2);

    let error = delete(&repository, admin_id(), Uuid::new_v4())
        .await
        .expect_err("missing");
    assert!(matches!(error, AccessError::NotFound(_)));
}

#[laravel::test]
async fn list_actions_and_options_respect_permissions_and_protection(_app: Application) {
    let protected = system_role();
    let editable = role("Editable", true);
    let inactive = role("Inactive", false);
    let protected_id = protected.id();
    let editable_id = editable.id();
    let inactive_id = inactive.id();
    let repository = FakeRoleRepository::with(vec![protected, editable, inactive]);

    let all = list(&repository, admin_id(), None).await.expect("all");
    assert_eq!(all.len(), 3);

    let editable_list = list(&repository, admin_id(), Some("EDIT")).await.expect("editable");
    assert!(editable_list.iter().all(|role| role.id() != protected_id));
    assert!(editable_list.iter().any(|role| role.id() == editable_id));

    let delete_list = list(&repository, admin_id(), Some("DELETE"))
        .await
        .expect("delete list");
    assert!(delete_list.iter().all(|role| !role.system_administrator()));

    let opts = options(&repository, admin_id()).await.expect("options");
    assert!(opts.iter().any(|option| option.id == editable_id));
    assert!(
        opts.iter()
            .all(|option| option.id != inactive_id && (option.id == editable_id || option.id == protected_id))
    );

    let error = list(&repository, operator_id(), None).await.expect_err("forbidden");
    assert!(matches!(error, AccessError::Forbidden(_)));
    let error = options(&repository, operator_id()).await.expect_err("forbidden");
    assert!(matches!(error, AccessError::Forbidden(_)));
}

#[laravel::test]
async fn find_returns_role_or_not_found(_app: Application) {
    let existing = role("Finance", true);
    let id = existing.id();
    let repository = FakeRoleRepository::with(vec![existing]);

    let found = find(&repository, admin_id(), id).await.expect("found");
    assert_eq!(found.id(), id);

    let error = find(&repository, admin_id(), Uuid::new_v4())
        .await
        .expect_err("missing");
    assert!(matches!(error, AccessError::NotFound(_)));
}
