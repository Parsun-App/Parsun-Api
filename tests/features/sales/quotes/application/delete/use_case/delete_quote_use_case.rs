use std::sync::{Arc, Mutex};

use app::features::sales::quotes::{
    application::delete::use_case::delete_quote_use_case::DeleteQuoteUseCase,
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
    linked: bool,
}

impl FakeQuoteRepository {
    fn with(quotes: Vec<Quote>) -> Self {
        Self {
            quotes: Arc::new(Mutex::new(quotes)),
            linked: false,
        }
    }

    fn linked(mut self) -> Self {
        self.linked = true;
        self
    }
}

impl QuoteRepository for FakeQuoteRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Quote>, QuoteError> {
        Ok(self.quotes.lock().expect("lock").iter().find(|q| q.id() == id).cloned())
    }

    async fn save(&self, quote: &Quote) -> Result<Quote, QuoteError> {
        Ok(quote.clone())
    }

    async fn delete(&self, id: Uuid) -> Result<(), QuoteError> {
        self.quotes.lock().expect("lock").retain(|q| q.id() != id);
        Ok(())
    }

    async fn next_sequence_for_year(&self, _year: i32) -> Result<i32, QuoteError> {
        Ok(1)
    }

    async fn find_page(&self, _filters: &QuoteListFilters) -> Result<(Vec<QuoteListProjection>, i64), QuoteError> {
        Ok((Vec::new(), 0))
    }

    async fn is_linked_to_invoice(&self, _id: Uuid) -> Result<bool, QuoteError> {
        Ok(self.linked)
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

#[tokio::test]
async fn deletes_draft_quote() {
    let quote = sample_quote();
    let id = quote.id();
    let repository = FakeQuoteRepository::with(vec![quote]);
    let use_case = DeleteQuoteUseCase::new(repository.clone());

    use_case.execute(id).await.expect("deleted");

    assert!(repository.find_by_id(id).await.expect("query").is_none());
}

#[tokio::test]
async fn rejects_linked_or_non_draft_or_missing_quote() {
    let quote = sample_quote();
    let id = quote.id();
    let use_case = DeleteQuoteUseCase::new(FakeQuoteRepository::with(vec![quote]).linked());
    let error = use_case.execute(id).await.expect_err("linked");
    assert!(matches!(error, QuoteError::State(_)));

    let mut cancelled = sample_quote();
    let cancelled_id = cancelled.id();
    cancelled.cancel("motivo").expect("cancel");
    let use_case = DeleteQuoteUseCase::new(FakeQuoteRepository::with(vec![cancelled]));
    let error = use_case.execute(cancelled_id).await.expect_err("state");
    assert!(matches!(error, QuoteError::State(_)));

    let use_case = DeleteQuoteUseCase::new(FakeQuoteRepository::with(vec![]));
    let error = use_case.execute(Uuid::new_v4()).await.expect_err("missing");
    assert!(matches!(error, QuoteError::NotFound(_)));
}
