use uuid::Uuid;

use crate::features::platform::auth::role::domain::entity::role::Role;

#[allow(async_fn_in_trait)]
pub trait RoleRepository {
    async fn roles(&self) -> laravel::Result<Vec<Role>>;
    async fn editable_roles(&self) -> laravel::Result<Vec<Role>>;
    async fn role(&self, id: Uuid) -> laravel::Result<Option<Role>>;
    async fn save_role(&self, role: &Role, create: bool) -> Result<(), String>;
    async fn delete_role(&self, id: Uuid) -> laravel::Result<()>;
    async fn role_referenced(&self, id: Uuid) -> laravel::Result<bool>;
}
