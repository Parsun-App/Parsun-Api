use uuid::Uuid;

use crate::features::catalog::categories::application::exceptions::CategoryError;
use crate::features::catalog::categories::domain::entity::Category;

#[allow(async_fn_in_trait)]
pub trait CategoryRepository {
    async fn exists_by_name(&self, name: &str) -> Result<bool, CategoryError>;
    async fn exists_by_name_and_id_not(&self, name: &str, exclude: Uuid) -> Result<bool, CategoryError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Category>, CategoryError>;
    async fn save(&self, category: &Category) -> Result<Category, CategoryError>;
    async fn count_active_products(&self, id: Uuid) -> Result<i64, CategoryError>;
    async fn find_all_with_filters(
        &self,
        search: Option<&str>,
        active: Option<bool>,
        delete_only: bool,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<(Category, bool)>, i64), CategoryError>;
}
