use uuid::Uuid;

use crate::catalog::price_types::application::exceptions::PriceTypeError;
use crate::catalog::price_types::domain::{entity::PriceType, repository::PriceTypeRepository};
use crate::catalog::price_types::infrastructure::persistence::{
    entities::PriceTypeEntity,
    repositories::SpringDataPriceTypeRepository,
};

#[derive(Clone, Default)]
pub struct JpaPriceTypeRepository {
    spring_data_repository: SpringDataPriceTypeRepository,
}

impl JpaPriceTypeRepository {
    pub fn new() -> Self { Self { spring_data_repository: SpringDataPriceTypeRepository::new() } }
}

impl PriceTypeRepository for JpaPriceTypeRepository {
    async fn exists_by_name(&self, name: &str) -> Result<bool, PriceTypeError> {
        self.spring_data_repository.exists_by_name(name).await
    }

    async fn exists_by_name_and_id_not(&self, name: &str, exclude: Uuid) -> Result<bool, PriceTypeError> {
        self.spring_data_repository.exists_by_name_and_id_not(name, exclude).await
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<PriceType>, PriceTypeError> {
        Ok(self.spring_data_repository.find_by_id(id).await?.map(|entity| entity.to_domain()))
    }

    async fn save(&self, price_type: &PriceType) -> Result<PriceType, PriceTypeError> {
        let entity = if self.spring_data_repository.find_by_id(price_type.id()).await?.is_some() {
            self.spring_data_repository.update(price_type).await?
        } else {
            self.spring_data_repository.insert(price_type).await?
        };
        Ok(entity.to_domain())
    }

    async fn delete(&self, id: Uuid) -> Result<(), PriceTypeError> {
        self.spring_data_repository.delete(id).await
    }

    async fn is_in_use(&self, id: Uuid) -> Result<bool, PriceTypeError> {
        self.spring_data_repository.is_in_use(id).await
    }

    async fn find_all_with_filters(
        &self,
        search: Option<&str>,
        active: Option<bool>,
        delete_only: bool,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<(PriceType, bool)>, i64), PriceTypeError> {
        let (rows, total) = self.spring_data_repository
            .find_all_with_filters(search, active, delete_only, page, size, order).await?;
        let result = rows.into_iter().map(|row| {
            let entity = PriceTypeEntity {
                id: row.id,
                name: row.name,
                description: row.description,
                active: row.active,
                created_at: row.created_at,
                updated_at: row.updated_at,
            };
            (entity.to_domain(), row.deletable)
        }).collect();
        Ok((result, total))
    }
}
