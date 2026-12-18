use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::features::platform::auth::authorization::application::exceptions::AccessError;
use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::department::domain::entity::department::Department;
use crate::features::platform::auth::department::domain::repository::access_repository::DepartmentRepository;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct DepartmentRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub active: Option<bool>,
    pub version: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DepartmentOption {
    pub id: Uuid,
    pub name: String,
}

pub fn department_value(department: &Department) -> Value {
    json!({
        "id": department.id(),
        "name": department.name(),
        "description": department.description(),
        "active": department.active(),
        "version": department.version(),
    })
}

pub async fn list<R: DepartmentRepository>(
    repository: &R,
    actor_id: Uuid,
    action: Option<&str>,
) -> Result<Vec<Department>, AccessError> {
    access_service::require_permission(actor_id, "DEPARTMENTS", "VIEW_LIST").await?;
    let mut departments = repository.departments().await?;
    if action == Some("DELETE") {
        access_service::require_permission(actor_id, "DEPARTMENTS", "DELETE").await?;
        let mut filtered = Vec::new();
        for department in departments {
            if !repository.department_referenced(department.id()).await? {
                filtered.push(department);
            }
        }
        departments = filtered;
    }
    Ok(departments)
}

pub async fn options<R: DepartmentRepository>(
    repository: &R,
    actor_id: Uuid,
) -> Result<Vec<DepartmentOption>, AccessError> {
    let current = access_service::resolve(actor_id).await?;
    let can_view = current.permissions.contains("USERS_VIEW_LIST");
    let can_manage = current.permissions.contains("USERS_CREATE") || current.permissions.contains("USERS_EDIT");
    if !can_view || !can_manage {
        return Err(AccessError::Forbidden("User administration required".into()));
    }
    let departments = repository.departments().await?;
    Ok(departments
        .into_iter()
        .filter(|department| department.active())
        .map(|department| DepartmentOption {
            id: department.id(),
            name: department.name().to_owned(),
        })
        .collect())
}

pub async fn find<R: DepartmentRepository>(
    repository: &R,
    actor_id: Uuid,
    id: Uuid,
) -> Result<Department, AccessError> {
    access_service::require_permission(actor_id, "DEPARTMENTS", "VIEW_DETAIL").await?;
    repository
        .department(id)
        .await?
        .ok_or_else(|| AccessError::NotFound("Department not found".into()))
}

pub async fn save<R: DepartmentRepository>(
    repository: &R,
    actor_id: Uuid,
    id: Option<Uuid>,
    request: DepartmentRequest,
) -> Result<Department, AccessError> {
    access_service::lock_administration().await?;
    let create = id.is_none();
    access_service::require_permission(actor_id, "DEPARTMENTS", if create { "CREATE" } else { "EDIT" }).await?;
    let target_id = id.unwrap_or_else(Uuid::new_v4);
    if !create {
        let current = repository
            .department(target_id)
            .await?
            .ok_or_else(|| AccessError::NotFound("Department not found".into()))?;
        let next_active = request.active.unwrap_or(true);
        if next_active != current.active() {
            access_service::require_active_toggle(actor_id).await?;
        }
        if request.version.is_none() {
            return Err(AccessError::Validation("Version is required".into()));
        }
    }
    let department = Department::new(
        target_id,
        request.name.as_deref().unwrap_or_default(),
        request.description.as_deref(),
        request.active.unwrap_or(true),
        if create { 0 } else { request.version.unwrap_or(0) },
    )
    .map_err(AccessError::Validation)?;

    let all = repository.departments().await?;
    if all
        .iter()
        .any(|other| other.id() != department.id() && other.name().eq_ignore_ascii_case(department.name()))
    {
        return Err(AccessError::Conflict("Department name already exists".into()));
    }
    if !department.active() && repository.department_referenced(department.id()).await? {
        return Err(AccessError::Conflict(
            "Reassign users before deactivating department".into(),
        ));
    }
    repository
        .save_department(&department, create)
        .await
        .map_err(AccessError::Conflict)?;
    repository
        .department(department.id())
        .await?
        .ok_or_else(|| AccessError::NotFound("Department not found".into()))
}

pub async fn delete<R: DepartmentRepository>(repository: &R, actor_id: Uuid, id: Uuid) -> Result<(), AccessError> {
    access_service::lock_administration().await?;
    access_service::require_permission(actor_id, "DEPARTMENTS", "DELETE").await?;
    repository
        .department(id)
        .await?
        .ok_or_else(|| AccessError::NotFound("Department not found".into()))?;
    if repository.department_referenced(id).await? {
        return Err(AccessError::Conflict(
            "Reassign users before deleting department".into(),
        ));
    }
    repository.delete_department(id).await?;
    Ok(())
}
