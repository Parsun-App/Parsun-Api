use uuid::Uuid;

use crate::features::catalog::price_types::application::exceptions::PriceTypeError;
use crate::features::catalog::price_types::domain::entity::PriceType;

#[allow(async_fn_in_trait)]
pub trait PriceTypeRepository {
    async fn exists_by_name(&self, name: &str) -> Result<bool, PriceTypeError>;
    async fn exists_by_name_and_id_not(&self, name: &str, exclude: Uuid) -> Result<bool, PriceTypeError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PriceType>, PriceTypeError>;
    async fn save(&self, price_type: &PriceType) -> Result<PriceType, PriceTypeError>;
    async fn delete(&self, id: Uuid) -> Result<(), PriceTypeError>;
    async fn is_in_use(&self, id: Uuid) -> Result<bool, PriceTypeError>;
    async fn find_all_with_filters(
        &self,
        search: Option<&str>,
        active: Option<bool>,
        delete_only: bool,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<(PriceType, bool)>, i64), PriceTypeError>;
}
