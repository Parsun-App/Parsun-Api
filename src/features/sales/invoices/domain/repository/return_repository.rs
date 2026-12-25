use uuid::Uuid;

use crate::features::sales::invoices::domain::{
    entity::r#return::{Return, ReturnListFilters, ReturnListProjection},
    exceptions::ReturnError,
};

#[allow(async_fn_in_trait)]
pub trait ReturnRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Return>, ReturnError>;
    async fn save(&self, returned: &Return) -> Result<Return, ReturnError>;
    async fn delete(&self, id: Uuid) -> Result<(), ReturnError>;
    async fn cancel(&self, id: Uuid, reason: &str, cancelled_by: Uuid) -> Result<(), ReturnError>;
    async fn next_sequence_for_year(&self, year: i32) -> Result<i32, ReturnError>;
    async fn find_page(&self, filters: &ReturnListFilters) -> Result<(Vec<ReturnListProjection>, i64), ReturnError>;
}
