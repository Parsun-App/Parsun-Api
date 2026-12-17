use uuid::Uuid;

use crate::features::platform::auth::department::domain::entity::department::Department;

#[allow(async_fn_in_trait)]
pub trait DepartmentRepository {
    async fn departments(&self) -> laravel::Result<Vec<Department>>;
    async fn department(&self, id: Uuid) -> laravel::Result<Option<Department>>;
    async fn save_department(&self, department: &Department, create: bool) -> Result<(), String>;
    async fn delete_department(&self, id: Uuid) -> laravel::Result<()>;
    async fn department_referenced(&self, id: Uuid) -> laravel::Result<bool>;
}
