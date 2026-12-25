use std::collections::HashSet;

use laravel::db;
use uuid::Uuid;

use crate::features::platform::auth::authorization::application::dto::response::CurrentAccess;
use crate::features::platform::auth::authorization::application::exceptions::AccessError;
use crate::features::platform::auth::authorization::domain::services::permission_catalog::all_permissions;
use crate::features::platform::auth::authorization::domain::services::permission_registry::actions_for;

#[derive(Debug, Clone)]
pub struct AccessContext {
    pub role_id: Uuid,
    pub role_name: String,
    pub department_id: Option<Uuid>,
    pub system_administrator: bool,
    pub permissions: HashSet<String>,
}

#[derive(Debug, db::FromRow)]
struct AccessRow {
    role_id: Uuid,
    user_active: bool,
    role_name: String,
    role_active: bool,
    system_key: Option<String>,
    department_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct RoleSnapshot {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub active: bool,
    pub version: i64,
    pub system_key: Option<String>,
}

impl RoleSnapshot {
    pub fn system_administrator(&self) -> bool {
        self.system_key.as_deref() == Some("SYSTEM_ADMIN")
    }
}

#[derive(Debug, db::FromRow)]
struct RoleRow {
    id: Uuid,
    name: String,
    description: Option<String>,
    active: bool,
    version: i64,
    system_key: Option<String>,
}

#[derive(Debug, db::FromRow)]
struct AssignmentRow {
    role_id: Uuid,
    department_id: Option<Uuid>,
    active: bool,
}

pub async fn resolve(user_id: Uuid) -> Result<AccessContext, AccessError> {
    let row: Option<AccessRow> = db::query!(
        "SELECT u.role_id, u.active AS user_active, r.name AS role_name,
                r.active AS role_active, r.system_key, u.department_id
         FROM users u
         JOIN auth_roles r ON r.id = u.role_id
         WHERE u.id = {user_id}"
    )
    .select_one_as()
    .await?;

    let Some(row) = row else {
        return Err(AccessError::Forbidden("Account unavailable".into()));
    };
    if !row.user_active {
        return Err(AccessError::Forbidden("Account unavailable".into()));
    }
    if !row.role_active {
        return Err(AccessError::Forbidden("Role unavailable".into()));
    }

    let system_administrator = row.system_key.as_deref() == Some("SYSTEM_ADMIN");
    let permissions = if system_administrator {
        all_permissions().into_iter().collect()
    } else {
        let role_id = row.role_id;
        let stored: Vec<String> = db::query!(
            "SELECT module || '_' || action AS code
             FROM auth_role_permissions WHERE role_id = {role_id} ORDER BY module, action"
        )
        .select_as::<String>()
        .await?;
        stored.into_iter().collect()
    };

    Ok(AccessContext {
        role_id: row.role_id,
        role_name: row.role_name,
        department_id: row.department_id,
        system_administrator,
        permissions,
    })
}

pub async fn require_permission(user_id: Uuid, module: &str, action: &str) -> Result<AccessContext, AccessError> {
    let code = format!("{module}_{action}");
    require_code(user_id, &code).await
}

pub async fn require_code(user_id: Uuid, code: &str) -> Result<AccessContext, AccessError> {
    let current = resolve(user_id).await?;
    if !current.permissions.contains(code) {
        return Err(AccessError::Forbidden(format!("Missing {code}")));
    }
    Ok(current)
}

pub async fn require_active_toggle(user_id: Uuid) -> Result<(), AccessError> {
    require_code(user_id, "SYSTEM_TOGGLE_ACTIVE").await?;
    Ok(())
}

pub async fn require_active_toggle_if_changed(
    actor_id: Uuid,
    current: bool,
    next: Option<bool>,
) -> Result<(), AccessError> {
    if next.is_some_and(|value| value != current) {
        require_active_toggle(actor_id).await?;
    }
    Ok(())
}

pub async fn lock_administration() -> Result<(), AccessError> {
    db::query!("INSERT INTO auth_administration_lock (id) VALUES (1) ON CONFLICT (id) DO NOTHING")
        .insert()
        .await?;
    Ok(())
}

pub async fn role_snapshot(role_id: Uuid) -> Result<Option<RoleSnapshot>, AccessError> {
    let row: Option<RoleRow> = db::query!(
        "SELECT id, name, description, active, version, system_key
         FROM auth_roles WHERE id = {role_id}"
    )
    .select_one_as()
    .await?;
    Ok(row.map(|row| RoleSnapshot {
        id: row.id,
        name: row.name,
        description: row.description,
        active: row.active,
        version: row.version,
        system_key: row.system_key,
    }))
}

pub async fn role_codes(role_id: Uuid, system_administrator: bool) -> Result<Vec<String>, AccessError> {
    if system_administrator {
        return Ok(all_permissions());
    }
    let codes: Vec<String> = db::query!(
        "SELECT module || '_' || action AS code
         FROM auth_role_permissions WHERE role_id = {role_id} ORDER BY module, action"
    )
    .select_as::<String>()
    .await?;
    Ok(codes)
}

pub async fn delegable_role(user_id: Uuid, role: &RoleSnapshot) -> Result<(), AccessError> {
    let actor = resolve(user_id).await?;
    if role.system_administrator() && !actor.system_administrator {
        return Err(AccessError::Forbidden(
            "Only a system administrator can assign the protected role".into(),
        ));
    }
    let codes = role_codes(role.id, role.system_administrator()).await?;
    delegable_codes(&actor, &codes)
}

pub fn delegable_codes(actor: &AccessContext, codes: &[String]) -> Result<(), AccessError> {
    for code in codes {
        if !actor.permissions.contains(code) {
            return Err(AccessError::Forbidden(
                "Cannot delegate permissions you do not possess".into(),
            ));
        }
    }
    Ok(())
}

pub async fn validate_assignment(
    user_id: Uuid,
    role_id: Uuid,
    department_id: Option<Uuid>,
) -> Result<RoleSnapshot, AccessError> {
    let role = role_snapshot(role_id)
        .await?
        .ok_or_else(|| AccessError::NotFound("Role not found".into()))?;
    if !role.active {
        return Err(AccessError::Conflict("Select an active role".into()));
    }
    if let Some(department_id) = department_id {
        let active: Option<bool> =
            db::query!("SELECT active FROM auth_departments WHERE id = {department_id}")
                .scalar::<bool>()
                .await?;
        let Some(department_active) = active else {
            return Err(AccessError::NotFound("Department not found".into()));
        };
        if !department_active {
            return Err(AccessError::Conflict("Select an active department".into()));
        }
    }
    delegable_role(user_id, &role).await?;
    Ok(role)
}

pub async fn validate_department_exists(department_id: Uuid) -> Result<(), AccessError> {
    let active: Option<bool> = db::query!("SELECT active FROM auth_departments WHERE id = {department_id}")
        .scalar::<bool>()
        .await?;
    if active.is_none() {
        return Err(AccessError::NotFound("Department not found".into()));
    }
    Ok(())
}

pub async fn authorize_account_mutation(
    actor_id: Uuid,
    target_id: Uuid,
    allow_self_service: bool,
) -> Result<(), AccessError> {
    if allow_self_service && target_id == actor_id {
        resolve(actor_id).await?;
        return Ok(());
    }
    require_permission(actor_id, "USERS", "EDIT").await?;
    let assignment: Option<AssignmentRow> =
        db::query!("SELECT role_id, department_id, active FROM users WHERE id = {target_id}")
            .select_one_as()
            .await?;
    let assignment = assignment.ok_or_else(|| AccessError::NotFound("User not found".into()))?;
    let role = role_snapshot(assignment.role_id)
        .await?
        .ok_or_else(|| AccessError::NotFound("Role not found".into()))?;
    delegable_role(actor_id, &role).await
}

pub async fn protect_administrator(
    actor_id: Uuid,
    target_user_id: Uuid,
    next_role_id: Option<Uuid>,
    next_active: bool,
) -> Result<(), AccessError> {
    let existing: Option<AssignmentRow> =
        db::query!("SELECT role_id, department_id, active FROM users WHERE id = {target_user_id}")
            .select_one_as()
            .await?;
    let Some(existing) = existing else {
        return Ok(());
    };
    let old_role = role_snapshot(existing.role_id)
        .await?
        .ok_or_else(|| AccessError::NotFound("Role not found".into()))?;
    delegable_role(actor_id, &old_role).await?;
    if !existing.active || !old_role.system_administrator() {
        return Ok(());
    }
    let retains = if next_active {
        match next_role_id {
            Some(role_id) => role_snapshot(role_id)
                .await?
                .is_some_and(|role| role.system_administrator()),
            None => false,
        }
    } else {
        false
    };
    if !retains {
        let count: i64 = db::query!(
            "SELECT COUNT(*) FROM users u
             JOIN auth_roles r ON r.id = u.role_id
             WHERE u.active = true AND r.active = true AND r.system_key = 'SYSTEM_ADMIN'"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
        if count <= 1 {
            return Err(AccessError::Conflict(
                "At least one active system administrator must remain".into(),
            ));
        }
    }
    Ok(())
}

pub fn permission_exists(module: &str, action: &str) -> bool {
    actions_for(module).is_some_and(|actions| actions.contains(&action))
}

#[derive(Debug, db::FromRow)]
struct CurrentAccessRow {
    role_id: Uuid,
    role_name: String,
    department_id: Option<Uuid>,
    system_key: Option<String>,
}

pub async fn current_access(user_id: Uuid) -> Result<CurrentAccess, AccessError> {
    let row: Option<CurrentAccessRow> = db::query!(
        "SELECT r.id AS role_id, r.name AS role_name, u.department_id, r.system_key
         FROM users u JOIN auth_roles r ON r.id = u.role_id WHERE u.id = {user_id}"
    )
    .select_one_as()
    .await?;
    let row = row.ok_or_else(|| AccessError::NotFound("User not found".into()))?;
    let system_administrator = row.system_key.as_deref().is_some_and(|key| key == "SYSTEM_ADMIN");
    let permissions = if system_administrator {
        all_permissions()
    } else {
        let role_id = row.role_id;
        db::query!("SELECT module || '_' || action AS code FROM auth_role_permissions WHERE role_id = {role_id} ORDER BY module, action")
            .select_as::<String>()
            .await?
    };
    Ok(CurrentAccess {
        role_id: row.role_id,
        role_name: row.role_name,
        department_id: row.department_id,
        system_administrator,
        permissions,
    })
}
