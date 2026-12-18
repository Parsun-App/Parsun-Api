use std::collections::HashMap;

use laravel::db;
use uuid::Uuid;

use crate::features::platform::auth::authorization::domain::services::permission_catalog::all_permissions;
use crate::features::platform::auth::authorization::domain::services::permission_registry::parse_code;
use crate::features::platform::auth::role::domain::entity::role::Role;
use crate::features::platform::auth::role::domain::repository::access_repository::RoleRepository;

#[derive(Debug, db::FromRow)]
struct RoleRow {
    id: Uuid,
    name: String,
    description: Option<String>,
    active: bool,
    version: i64,
    system_key: Option<String>,
}

impl RoleRow {
    fn into_domain(self, codes: Vec<String>) -> Role {
        Role::reconstitute(
            self.id,
            self.name,
            self.description,
            self.active,
            self.version,
            self.system_key,
            codes,
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct PostgresAccessRepository;

impl PostgresAccessRepository {
    pub fn new() -> Self {
        Self
    }

    async fn all_grants(&self) -> laravel::Result<HashMap<Uuid, Vec<String>>> {
        #[derive(Debug, db::FromRow)]
        struct GrantRow {
            role_id: Uuid,
            code: String,
        }
        let rows: Vec<GrantRow> =
            db::query!("SELECT role_id, module || '_' || action AS code FROM auth_role_permissions")
                .select_as()
                .await?;
        let mut grants: HashMap<Uuid, Vec<String>> = HashMap::new();
        for row in rows {
            grants.entry(row.role_id).or_default().push(row.code);
        }
        Ok(grants)
    }
}

impl RoleRepository for PostgresAccessRepository {
    async fn roles(&self) -> laravel::Result<Vec<Role>> {
        self.load_roles(false).await
    }

    async fn editable_roles(&self) -> laravel::Result<Vec<Role>> {
        self.load_roles(true).await
    }

    async fn role(&self, id: Uuid) -> laravel::Result<Option<Role>> {
        let row: Option<RoleRow> = db::query!(
            "SELECT id, name, description, active, version, system_key
             FROM auth_roles WHERE id = {id}"
        )
        .select_one_as()
        .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let codes = if row.system_key.as_deref() == Some("SYSTEM_ADMIN") {
            all_permissions()
        } else {
            db::query!("SELECT module || '_' || action AS code FROM auth_role_permissions WHERE role_id = {id}")
                .select_as::<String>()
                .await?
        };
        Ok(Some(row.into_domain(codes)))
    }

    async fn save_role(&self, role: &Role, create: bool) -> Result<(), String> {
        let id = role.id();
        let name = role.name().to_owned();
        let description = role.description().map(str::to_owned);
        let active = role.active();
        if create {
            db::query!(
                "INSERT INTO auth_roles (id, name, description, active, version, system_key)
                 VALUES ({id}, {name}, {description}, {active}, 0, NULL)"
            )
            .insert()
            .await
            .map_err(|error| error.to_string())?;
        } else {
            let version = role.version();
            let changed = db::query!(
                "UPDATE auth_roles
                 SET name = {name}, description = {description}, active = {active}, version = version + 1
                 WHERE id = {id} AND version = {version}"
            )
            .update()
            .await
            .map_err(|error| error.to_string())?;
            if changed != 1 {
                return Err("Record changed; reload and retry".into());
            }
        }
        db::query!("DELETE FROM auth_role_permissions WHERE role_id = {id}")
            .delete()
            .await
            .map_err(|error| error.to_string())?;
        for code in role.codes() {
            if let Some((module, action)) = parse_code(code) {
                let module = module.to_owned();
                let action = action.to_owned();
                db::query!(
                    "INSERT INTO auth_role_permissions (role_id, module, action)
                     VALUES ({id}, {module}, {action})"
                )
                .insert()
                .await
                .map_err(|error| error.to_string())?;
            }
        }
        Ok(())
    }

    async fn delete_role(&self, id: Uuid) -> laravel::Result<()> {
        db::query!("DELETE FROM auth_roles WHERE id = {id}").delete().await?;
        Ok(())
    }

    async fn role_referenced(&self, id: Uuid) -> laravel::Result<bool> {
        let count: i64 = db::query!("SELECT COUNT(*) FROM users WHERE role_id = {id}")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count > 0)
    }
}

impl PostgresAccessRepository {
    async fn load_roles(&self, editable_only: bool) -> laravel::Result<Vec<Role>> {
        let rows: Vec<RoleRow> = if editable_only {
            db::query!(
                "SELECT id, name, description, active, version, system_key
                 FROM auth_roles WHERE system_key IS NULL OR system_key <> 'SYSTEM_ADMIN'
                 ORDER BY name"
            )
            .select_as()
            .await?
        } else {
            db::query!(
                "SELECT id, name, description, active, version, system_key
                 FROM auth_roles ORDER BY name"
            )
            .select_as()
            .await?
        };
        let grants = self.all_grants().await?;
        let all = all_permissions();
        Ok(rows
            .into_iter()
            .map(|row| {
                let codes = if row.system_key.as_deref() == Some("SYSTEM_ADMIN") {
                    all.clone()
                } else {
                    grants.get(&row.id).cloned().unwrap_or_default()
                };
                row.into_domain(codes)
            })
            .collect())
    }
}
