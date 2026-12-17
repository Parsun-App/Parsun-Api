use uuid::Uuid;

use crate::features::sales::quotes::domain::{
    entity::quote::{Quote, QuoteListFilters, QuoteListProjection},
    exceptions::QuoteError,
};

#[allow(async_fn_in_trait)]
pub trait QuoteRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Quote>, QuoteError>;
    async fn save(&self, quote: &Quote) -> Result<Quote, QuoteError>;
    async fn delete(&self, id: Uuid) -> Result<(), QuoteError>;
    async fn next_sequence_for_year(&self, year: i32) -> Result<i32, QuoteError>;
    async fn find_page(
        &self,
        filters: &QuoteListFilters,
    ) -> Result<(Vec<QuoteListProjection>, i64), QuoteError>;
    async fn is_linked_to_invoice(&self, id: Uuid) -> Result<bool, QuoteError>;
}
