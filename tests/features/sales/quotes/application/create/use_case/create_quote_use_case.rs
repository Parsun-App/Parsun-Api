use laravel::testing::prelude::*;

use app::features::sales::quotes::{
    application::create::{
        request::create_quote_request::CreateQuoteRequest, use_case::create_quote_use_case::CreateQuoteUseCase,
    },
    domain::{
        entity::quote::{Quote, QuoteListFilters, QuoteListProjection},
        exceptions::QuoteError,
        repository::quote_repository::QuoteRepository,
    },
};
use uuid::Uuid;

#[derive(Clone, Default)]
struct FakeQuoteRepository;

impl QuoteRepository for FakeQuoteRepository {
    async fn find_by_id(&self, _id: Uuid) -> Result<Option<Quote>, QuoteError> {
        Ok(None)
    }

    async fn save(&self, quote: &Quote) -> Result<Quote, QuoteError> {
        Ok(quote.clone())
    }

    async fn delete(&self, _id: Uuid) -> Result<(), QuoteError> {
        Ok(())
    }

    async fn next_sequence_for_year(&self, _year: i32) -> Result<i32, QuoteError> {
        Ok(1)
    }

    async fn find_page(&self, _filters: &QuoteListFilters) -> Result<(Vec<QuoteListProjection>, i64), QuoteError> {
        Ok((Vec::new(), 0))
    }

    async fn is_linked_to_invoice(&self, _id: Uuid) -> Result<bool, QuoteError> {
        Ok(false)
    }
}

#[tokio::test]
async fn requires_customer_before_persisting() {
    let use_case = CreateQuoteUseCase::new(FakeQuoteRepository);
    let error = use_case
        .execute(
            CreateQuoteRequest {
                customer_id: None,
                expiry_date: None,
                notes: None,
                lines: None,
            },
            Uuid::new_v4(),
        )
        .await
        .expect_err("missing customer");
    assert!(matches!(error, QuoteError::Validation(_)));
}

#[laravel::test]
async fn rejects_unknown_customer(app: Application) {
    let use_case = CreateQuoteUseCase::new(
        app::features::sales::quotes::infrastructure::persistence::adapters::postgres_quote_repository_adapter::PostgresQuoteRepositoryAdapter::new(),
    );
    let error = use_case
        .execute(
            CreateQuoteRequest {
                customer_id: Some(Uuid::new_v4()),
                expiry_date: None,
                notes: None,
                lines: Some(Vec::new()),
            },
            crate::support::auth::admin_id(),
        )
        .await
        .expect_err("unknown customer");
    assert!(matches!(error, QuoteError::Validation(_)));
}
