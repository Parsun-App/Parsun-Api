use uuid::Uuid;

use crate::features::platform::auth::user::domain::entity::user::User;

#[allow(async_fn_in_trait)]
pub trait UserRepository {
    async fn find_by_id(&self, id: Uuid) -> laravel::Result<Option<User>>;
    async fn find_by_email(&self, email: &str) -> laravel::Result<Option<User>>;
    async fn exists_by_email(&self, email: &str) -> laravel::Result<bool>;
    async fn save(&self, user: &User, create: bool) -> laravel::Result<User>;
    async fn delete(&self, id: Uuid) -> laravel::Result<()>;
    async fn has_associated_records(&self, id: Uuid) -> laravel::Result<bool>;
    async fn find_ids_with_associated_records(&self, ids: &[Uuid]) -> laravel::Result<Vec<Uuid>>;
    async fn find_all_with_filters(
        &self,
        search: Option<&str>,
        role_id: Option<Uuid>,
        active: Option<bool>,
        exclude_id: Option<Uuid>,
        page: i64,
        size: i64,
        order_by: &str,
        order_dir: &str,
    ) -> laravel::Result<(Vec<User>, i64)>;
    async fn update_photo(&self, id: Uuid, photo_path: Option<&str>) -> laravel::Result<()>;
}
