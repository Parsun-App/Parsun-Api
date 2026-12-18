use laravel::db;
use uuid::Uuid;

use crate::features::platform::auth::department::domain::entity::department::Department;
use crate::features::platform::auth::department::domain::repository::access_repository::DepartmentRepository;

#[derive(Debug, db::FromRow)]
struct DepartmentRow {
    id: Uuid,
    name: String,
    description: Option<String>,
    active: bool,
    version: i64,
}

impl DepartmentRow {
    fn into_domain(self) -> Department {
        Department::reconstitute(self.id, self.name, self.description, self.active, self.version)
    }
}

#[derive(Debug, Clone, Default)]
pub struct PostgresAccessRepository;

impl PostgresAccessRepository {
    pub fn new() -> Self {
        Self
    }
}

impl DepartmentRepository for PostgresAccessRepository {
    async fn departments(&self) -> laravel::Result<Vec<Department>> {
        let rows: Vec<DepartmentRow> =
            db::query!("SELECT id, name, description, active, version FROM auth_departments ORDER BY name")
                .select_as()
                .await?;
        Ok(rows.into_iter().map(DepartmentRow::into_domain).collect())
    }

    async fn department(&self, id: Uuid) -> laravel::Result<Option<Department>> {
        let row: Option<DepartmentRow> =
            db::query!("SELECT id, name, description, active, version FROM auth_departments WHERE id = {id}")
                .select_one_as()
                .await?;
        Ok(row.map(DepartmentRow::into_domain))
    }

    async fn save_department(&self, department: &Department, create: bool) -> Result<(), String> {
        let id = department.id();
        let name = department.name().to_owned();
        let description = department.description().map(str::to_owned);
        let active = department.active();
        if create {
            db::query!(
                "INSERT INTO auth_departments (id, name, description, active, version)
                 VALUES ({id}, {name}, {description}, {active}, 0)"
            )
            .insert()
            .await
            .map_err(|error| error.to_string())?;
        } else {
            let version = department.version();
            let changed = db::query!(
                "UPDATE auth_departments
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
        Ok(())
    }

    async fn delete_department(&self, id: Uuid) -> laravel::Result<()> {
        db::query!("DELETE FROM auth_departments WHERE id = {id}")
            .delete()
            .await?;
        Ok(())
    }

    async fn department_referenced(&self, id: Uuid) -> laravel::Result<bool> {
        let count: i64 = db::query!("SELECT COUNT(*) FROM users WHERE department_id = {id}")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count > 0)
    }
}
