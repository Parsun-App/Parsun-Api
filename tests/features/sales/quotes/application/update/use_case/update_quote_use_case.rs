use std::sync::{Arc, Mutex};

use app::features::sales::quotes::{
    application::update::{
        request::update_quote_request::UpdateQuoteRequest, use_case::update_quote_use_case::UpdateQuoteUseCase,
    },
    domain::{
        entity::quote::{Quote, QuoteListFilters, QuoteListProjection},
        exceptions::QuoteError,
        repository::quote_repository::QuoteRepository,
    },
};
use uuid::Uuid;

#[derive(Clone, Default)]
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

#[tokio::test]
async fn returns_not_found_for_missing_quote() {
    let use_case = UpdateQuoteUseCase::new(FakeQuoteRepository::default());
    let error = use_case
        .execute(
            Uuid::new_v4(),
            UpdateQuoteRequest {
                expiry_date: None,
                notes: Some("nuevo".into()),
                lines: None,
            },
        )
        .await
        .expect_err("missing");
    assert!(matches!(error, QuoteError::NotFound(_)));
}

#[tokio::test]
async fn rejects_locked_quote_before_building_lines() {
    let mut quote = Quote::create(
        "PRE-2026-0001".into(),
        Uuid::new_v4(),
        "Cliente".into(),
        "J-12345678-9".into(),
        None,
        None,
        None,
        None,
        vec![
            app::features::sales::quotes::domain::entity::quote_line::QuoteLine::create(
                Uuid::new_v4(),
                "Harina".into(),
                "P-001".into(),
                None,
                1.0,
                10.0,
            ),
        ],
    )
    .expect("quote");
    quote.cancel("motivo").expect("cancel");
    let id = quote.id();
    let use_case = UpdateQuoteUseCase::new(FakeQuoteRepository(Arc::new(Mutex::new(vec![quote]))));
    let error = use_case
        .execute(
            id,
            UpdateQuoteRequest {
                expiry_date: None,
                notes: None,
                lines: Some(Vec::new()),
            },
        )
        .await
        .expect_err("locked");
    assert!(matches!(error, QuoteError::State(_)));
}
