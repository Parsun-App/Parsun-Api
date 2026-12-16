use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct PermissionAccess {
    pub system_administrator: bool,
    pub permissions: Vec<String>,
}

#[allow(async_fn_in_trait)]
pub trait PermissionAccessGateway {
    async fn resolve(&self, user_id: Uuid) -> laravel::Result<PermissionAccess>;
}
