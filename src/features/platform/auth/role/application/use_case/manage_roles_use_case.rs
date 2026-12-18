use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::features::platform::auth::authorization::application::exceptions::AccessError;
use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::authorization::domain::services::permission_registry::{
    parse_code, require_module_roots,
};
use crate::features::platform::auth::role::domain::entity::role::Role;
use crate::features::platform::auth::role::domain::repository::access_repository::RoleRepository;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct RoleRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub active: Option<bool>,
    pub version: Option<i64>,
    pub permissions: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleOption {
    pub id: Uuid,
    pub name: String,
}

pub fn role_value(role: &Role) -> Value {
    json!({
        "id": role.id(),
        "name": role.name(),
        "description": role.description(),
        "active": role.active(),
        "version": role.version(),
        "systemKey": role.system_key(),
        "permissions": role.codes(),
    })
}

async fn assignable(actor_id: Uuid, role: &Role) -> bool {
    let snapshot = access_service::RoleSnapshot {
        id: role.id(),
        name: role.name().to_owned(),
        description: role.description().map(str::to_owned),
        active: role.active(),
        version: role.version(),
        system_key: role.system_key().map(str::to_owned),
    };
    access_service::delegable_role(actor_id, &snapshot).await.is_ok()
}

fn parse_permissions(codes: Option<Vec<String>>) -> Result<Vec<String>, String> {
    let mut result: Vec<String> = Vec::new();
    let Some(codes) = codes else {
        return Ok(result);
    };
    for code in codes {
        let trimmed = code.trim().to_owned();
        let Some((module, action)) = parse_code(&trimmed) else {
            return Err(format!("Unsupported permission: {trimmed}"));
        };
        if !access_service::permission_exists(module, action) {
            return Err(format!("Unsupported permission: {trimmed}"));
        }
        if !result.contains(&trimmed) {
            result.push(trimmed);
        }
    }
    require_module_roots(&result)?;
    Ok(result)
}

pub async fn list<R: RoleRepository>(
    repository: &R,
    actor_id: Uuid,
    action: Option<&str>,
) -> Result<Vec<Role>, AccessError> {
    access_service::require_permission(actor_id, "ROLES", "VIEW_LIST").await?;
    if action == Some("EDIT") {
        access_service::require_permission(actor_id, "ROLES", "EDIT").await?;
        let roles = repository.editable_roles().await?;
        let mut result = Vec::new();
        for role in roles {
            if assignable(actor_id, &role).await {
                result.push(role);
            }
        }
        return Ok(result);
    }
    if action == Some("DELETE") {
        access_service::require_permission(actor_id, "ROLES", "DELETE").await?;
        let roles = repository.roles().await?;
        let mut result = Vec::new();
        for role in roles {
            if !role.system_administrator()
                && !repository.role_referenced(role.id()).await?
                && assignable(actor_id, &role).await
            {
                result.push(role);
            }
        }
        return Ok(result);
    }
    Ok(repository.roles().await?)
}

pub async fn options<R: RoleRepository>(repository: &R, actor_id: Uuid) -> Result<Vec<RoleOption>, AccessError> {
    let current = access_service::resolve(actor_id).await?;
    let can_view = current.permissions.contains("USERS_VIEW_LIST");
    let can_manage = current.permissions.contains("USERS_CREATE") || current.permissions.contains("USERS_EDIT");
    if !can_view || !can_manage {
        return Err(AccessError::Forbidden("User administration required".into()));
    }
    let roles = repository.roles().await?;
    let mut result = Vec::new();
    for role in roles {
        if role.active() && assignable(actor_id, &role).await {
            result.push(RoleOption {
                id: role.id(),
                name: role.name().to_owned(),
            });
        }
    }
    Ok(result)
}

pub async fn find<R: RoleRepository>(repository: &R, actor_id: Uuid, id: Uuid) -> Result<Role, AccessError> {
    access_service::require_permission(actor_id, "ROLES", "VIEW_DETAIL").await?;
    repository
        .role(id)
        .await?
        .ok_or_else(|| AccessError::NotFound("Role not found".into()))
}

pub async fn save<R: RoleRepository>(
    repository: &R,
    actor_id: Uuid,
    id: Option<Uuid>,
    request: RoleRequest,
) -> Result<Role, AccessError> {
    access_service::lock_administration().await?;
    let create = id.is_none();
    access_service::require_permission(actor_id, "ROLES", if create { "CREATE" } else { "EDIT" }).await?;
    let target_id = id.unwrap_or_else(Uuid::new_v4);
    if !create {
        let previous = repository
            .role(target_id)
            .await?
            .ok_or_else(|| AccessError::NotFound("Role not found".into()))?;
        if previous.system_administrator() {
            return Err(AccessError::Conflict("Protected system role cannot be changed".into()));
        }
        let next_active = request.active.unwrap_or(true);
        if next_active != previous.active() {
            access_service::require_active_toggle(actor_id).await?;
        }
        let snapshot = access_service::RoleSnapshot {
            id: previous.id(),
            name: previous.name().to_owned(),
            description: previous.description().map(str::to_owned),
            active: previous.active(),
            version: previous.version(),
            system_key: previous.system_key().map(str::to_owned),
        };
        access_service::delegable_role(actor_id, &snapshot).await?;
        if request.version.is_none() {
            return Err(AccessError::Validation("Version is required".into()));
        }
    }
    let codes = parse_permissions(request.permissions).map_err(AccessError::Validation)?;
    let role = Role::new(
        target_id,
        request.name.as_deref().unwrap_or_default(),
        request.description.as_deref(),
        request.active.unwrap_or(true),
        if create { 0 } else { request.version.unwrap_or(0) },
        None,
        codes,
    )
    .map_err(AccessError::Validation)?;

    let all = repository.roles().await?;
    if all
        .iter()
        .any(|other| other.id() != role.id() && other.name().eq_ignore_ascii_case(role.name()))
    {
        return Err(AccessError::Conflict("Role name already exists".into()));
    }
    if !role.active() && repository.role_referenced(role.id()).await? {
        return Err(AccessError::Conflict("Reassign users before deactivating role".into()));
    }
    let snapshot = access_service::RoleSnapshot {
        id: role.id(),
        name: role.name().to_owned(),
        description: role.description().map(str::to_owned),
        active: role.active(),
        version: role.version(),
        system_key: role.system_key().map(str::to_owned),
    };
    access_service::delegable_role(actor_id, &snapshot).await?;
    repository
        .save_role(&role, create)
        .await
        .map_err(AccessError::Conflict)?;
    repository
        .role(role.id())
        .await?
        .ok_or_else(|| AccessError::NotFound("Role not found".into()))
}

pub async fn delete<R: RoleRepository>(repository: &R, actor_id: Uuid, id: Uuid) -> Result<(), AccessError> {
    access_service::lock_administration().await?;
    access_service::require_permission(actor_id, "ROLES", "DELETE").await?;
    let role = repository
        .role(id)
        .await?
        .ok_or_else(|| AccessError::NotFound("Role not found".into()))?;
    if role.system_administrator() || repository.role_referenced(id).await? {
        return Err(AccessError::Conflict(
            "Protected or referenced role cannot be deleted".into(),
        ));
    }
    let snapshot = access_service::RoleSnapshot {
        id: role.id(),
        name: role.name().to_owned(),
        description: role.description().map(str::to_owned),
        active: role.active(),
        version: role.version(),
        system_key: role.system_key().map(str::to_owned),
    };
    access_service::delegable_role(actor_id, &snapshot).await?;
    repository.delete_role(id).await?;
    Ok(())
}
