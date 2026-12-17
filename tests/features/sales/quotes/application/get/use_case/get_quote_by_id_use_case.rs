use std::sync::{Arc, Mutex};

use app::features::sales::quotes::{
    application::get::use_case::get_quote_by_id_use_case::GetQuoteByIdUseCase,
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
struct FakeQuoteRepository(Arc<Mutex<Vec<Quote>>>);

impl QuoteRepository for FakeQuoteRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Quote>, QuoteError> {
        Ok(self.0.lock().expect("lock").iter().find(|q| q.id() == id).cloned())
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
            2.0,
            10.0,
        )],
    )
    .expect("quote")
}

#[tokio::test]
async fn returns_detail_response_or_not_found() {
    let quote = sample_quote();
    let id = quote.id();
    let use_case = GetQuoteByIdUseCase::new(FakeQuoteRepository(Arc::new(Mutex::new(vec![quote]))));

    let response = use_case.execute(id).await.expect("found");
    assert_eq!(response.id, id);
    assert_eq!(response.quote_number, "PRE-2026-0001");
    assert_eq!(response.subtotal, 20.0);
    assert_eq!(response.lines.len(), 1);

    let error = use_case.execute(Uuid::new_v4()).await.expect_err("missing");
    assert!(matches!(error, QuoteError::NotFound(_)));
}
