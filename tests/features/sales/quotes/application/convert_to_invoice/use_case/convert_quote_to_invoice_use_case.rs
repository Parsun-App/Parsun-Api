use std::sync::{Arc, Mutex};

use app::features::sales::quotes::{
    application::convert_to_invoice::{
        request::convert_quote_to_invoice_request::ConvertQuoteToInvoiceRequest,
        use_case::convert_quote_to_invoice_use_case::ConvertQuoteToInvoiceUseCase,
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

fn request(payment_type: Option<&str>) -> ConvertQuoteToInvoiceRequest {
    ConvertQuoteToInvoiceRequest {
        payment_type: payment_type.map(str::to_owned),
        confirmation_password: None,
        use_balance: None,
        balance_amount: None,
        payment_method_id: None,
        payment_splits: None,
        issue_date: Some("2026-12-16".into()),
    }
}

#[tokio::test]
async fn returns_not_found_and_rejects_invalid_payment_before_db() {
    let use_case = ConvertQuoteToInvoiceUseCase::new(FakeQuoteRepository::default());
    let error = use_case
        .execute(Uuid::new_v4(), request(Some("CASH")), Uuid::new_v4())
        .await
        .expect_err("missing");
    assert!(matches!(error, QuoteError::NotFound(_)));

    let sample = quote();
    let id = sample.id();
    let use_case = ConvertQuoteToInvoiceUseCase::new(FakeQuoteRepository(Arc::new(Mutex::new(vec![sample]))));
    let error = use_case
        .execute(id, request(Some("BITCOIN")), Uuid::new_v4())
        .await
        .expect_err("invalid payment");
    assert!(matches!(error, QuoteError::Validation(_)));
}

#[tokio::test]
async fn rejects_non_draft_quote() {
    let mut sample = quote();
    sample.cancel("motivo").expect("cancel");
    let id = sample.id();
    let use_case = ConvertQuoteToInvoiceUseCase::new(FakeQuoteRepository(Arc::new(Mutex::new(vec![sample]))));
    let error = use_case
        .execute(id, request(Some("CASH")), Uuid::new_v4())
        .await
        .expect_err("state");
    assert!(matches!(error, QuoteError::State(_)));
}
