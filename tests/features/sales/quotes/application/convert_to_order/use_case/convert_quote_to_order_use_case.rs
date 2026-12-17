use std::sync::{Arc, Mutex};

use app::features::sales::quotes::{
    application::convert_to_order::use_case::convert_quote_to_order_use_case::ConvertQuoteToOrderUseCase,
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

fn quote() -> Quote {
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
async fn returns_not_found_and_rejects_non_draft() {
    let use_case = ConvertQuoteToOrderUseCase::new(FakeQuoteRepository::default());
    let error = use_case
        .execute(Uuid::new_v4(), Uuid::new_v4())
        .await
        .expect_err("missing");
    assert!(matches!(error, QuoteError::NotFound(_)));

    let mut cancelled = quote();
    let id = cancelled.id();
    cancelled.cancel("motivo").expect("cancel");
    let use_case = ConvertQuoteToOrderUseCase::new(FakeQuoteRepository(Arc::new(Mutex::new(vec![cancelled]))));
    let error = use_case.execute(id, Uuid::new_v4()).await.expect_err("state");
    assert!(matches!(error, QuoteError::State(_)));
}

#[tokio::test]
async fn customer_draft_without_allocations_cannot_convert() {
    let original = quote();
    let customer_draft = Quote::reconstitute(
        original.id(),
        original.quote_number().into(),
        original.customer_id(),
        original.customer_name().into(),
        original.customer_rif().into(),
        None,
        None,
        "CUSTOMER_DRAFT".into(),
        None,
        None,
        original.subtotal(),
        None,
        None,
        None,
        None,
        None,
        None,
        original.lines().to_vec(),
        String::new(),
        String::new(),
    );
    let id = customer_draft.id();
    let use_case = ConvertQuoteToOrderUseCase::new(FakeQuoteRepository(Arc::new(Mutex::new(vec![customer_draft]))));
    let error = use_case
        .execute(id, Uuid::new_v4())
        .await
        .expect_err("needs allocation");
    assert!(matches!(error, QuoteError::State(_)));
}
