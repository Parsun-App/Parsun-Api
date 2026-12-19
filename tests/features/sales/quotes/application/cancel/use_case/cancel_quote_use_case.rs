use std::sync::{Arc, Mutex};

use laravel::testing::prelude::*;

use app::features::sales::quotes::{
    application::cancel::{
        request::cancel_quote_request::CancelQuoteRequest, use_case::cancel_quote_use_case::CancelQuoteUseCase,
    },
    domain::{
        entity::{
            quote::{Quote, QuoteListFilters, QuoteListProjection},
            quote_line::QuoteLine,
        },
        exceptions::QuoteError,
        repository::quote_repository::QuoteRepository,
    },
};
use uuid::Uuid;

#[derive(Clone)]
struct FakeQuoteRepository {
    quotes: Arc<Mutex<Vec<Quote>>>,
}

impl FakeQuoteRepository {
    fn with(quotes: Vec<Quote>) -> Self {
        Self {
            quotes: Arc::new(Mutex::new(quotes)),
        }
    }
}

impl QuoteRepository for FakeQuoteRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Quote>, QuoteError> {
        Ok(self
            .quotes
            .lock()
            .expect("lock")
            .iter()
            .find(|quote| quote.id() == id)
            .cloned())
    }

    async fn save(&self, quote: &Quote) -> Result<Quote, QuoteError> {
        let mut quotes = self.quotes.lock().expect("lock");
        match quotes.iter_mut().find(|stored| stored.id() == quote.id()) {
            Some(stored) => *stored = quote.clone(),
            None => quotes.push(quote.clone()),
        }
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

fn sample_quote() -> Quote {
    Quote::create(
        "PRE-2026-0001".into(),
        Uuid::new_v4(),
        "Cliente".into(),
        "J-12345678-9".into(),
        None,
        None,
        None,
        None,
        vec![QuoteLine::create(
            Uuid::new_v4(),
            "Harina".into(),
            "P-001".into(),
            None,
            1.0,
            10.0,
        )],
    )
    .expect("quote")
}

#[laravel::test]
async fn cancels_draft_quote_and_persists_reason(_app: Application) {
    let quote = sample_quote();
    let id = quote.id();
    let repository = FakeQuoteRepository::with(vec![quote]);
    let use_case = CancelQuoteUseCase::new(repository.clone());

    use_case
        .execute(
            id,
            CancelQuoteRequest {
                reason: Some("Cliente desistio".into()),
            },
        )
        .await
        .expect("cancelled");

    let stored = repository.find_by_id(id).await.expect("query").expect("stored");
    assert_eq!(stored.status(), "CANCELLED");
    assert_eq!(stored.cancelled_reason(), Some("Cliente desistio"));
}

#[tokio::test]
async fn rejects_blank_reason_and_missing_quote() {
    let quote = sample_quote();
    let id = quote.id();
    let use_case = CancelQuoteUseCase::new(FakeQuoteRepository::with(vec![quote]));

    let error = use_case
        .execute(
            id,
            CancelQuoteRequest {
                reason: Some("  ".into()),
            },
        )
        .await
        .expect_err("blank");
    assert!(matches!(error, QuoteError::Validation(_)));

    let error = use_case
        .execute(
            Uuid::new_v4(),
            CancelQuoteRequest {
                reason: Some("motivo".into()),
            },
        )
        .await
        .expect_err("missing");
    assert!(matches!(error, QuoteError::NotFound(_)));
}

#[tokio::test]
async fn rejects_cancelling_non_draft_quote() {
    let mut quote = sample_quote();
    quote.cancel("primero").expect("cancel");
    let id = quote.id();
    let use_case = CancelQuoteUseCase::new(FakeQuoteRepository::with(vec![quote]));

    let error = use_case
        .execute(
            id,
            CancelQuoteRequest {
                reason: Some("segundo".into()),
            },
        )
        .await
        .expect_err("locked");
    assert!(matches!(error, QuoteError::State(_)));
}
