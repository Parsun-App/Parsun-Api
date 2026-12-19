use std::sync::{Arc, Mutex};

use app::features::sales::quotes::{
    application::list::use_case::get_quotes_use_case::GetQuotesUseCase,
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
struct FakeQuoteRepository {
    last_filters: Arc<Mutex<Option<QuoteListFilters>>>,
}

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

    async fn find_page(&self, filters: &QuoteListFilters) -> Result<(Vec<QuoteListProjection>, i64), QuoteError> {
        *self.last_filters.lock().expect("lock") = Some(filters.clone());
        Ok((
            vec![QuoteListProjection {
                id: Uuid::new_v4(),
                quote_number: "PRE-2026-0001".into(),
                customer_id: Uuid::new_v4(),
                customer_name: "Cliente".into(),
                customer_rif: "J-12345678-9".into(),
                status: "DRAFT".into(),
                expiry_date: None,
                subtotal: 10.0,
                created_by: None,
                created_by_name: None,
                created_at: "2026-01-01T10:00:00".into(),
                updated_at: "2026-01-01T10:00:00".into(),
                stock_assigned: true,
            }],
            1,
        ))
    }

    async fn is_linked_to_invoice(&self, _id: Uuid) -> Result<bool, QuoteError> {
        Ok(false)
    }
}

#[tokio::test]
async fn returns_page_and_normalizes_pagination() {
    let repository = FakeQuoteRepository::default();
    let use_case = GetQuotesUseCase::new(repository.clone());

    let page = use_case
        .execute_page(
            None,
            None,
            None,
            Some("DRAFT".into()),
            None,
            None,
            Some("PRE".into()),
            -1,
            0,
            None,
            None,
            None,
        )
        .await
        .expect("page");

    assert_eq!(page.content.len(), 1);
    assert_eq!(page.total_elements, 1);
    assert_eq!(page.size, 10);
    assert_eq!(page.number, 0);
    let filters = repository.last_filters.lock().expect("lock").clone().expect("filters");
    assert_eq!(filters.status.as_deref(), Some("DRAFT"));
    assert_eq!(filters.order_by, "createdAt");
    assert_eq!(filters.order_dir, "desc");
    assert!(!filters.eligible_for_deletion_only);
}

#[tokio::test]
async fn delete_action_restricts_to_drafts_not_linked_to_invoice() {
    let repository = FakeQuoteRepository::default();
    let use_case = GetQuotesUseCase::new(repository.clone());

    use_case
        .execute_page(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            10,
            None,
            None,
            Some("DELETE".into()),
        )
        .await
        .expect("page");
    let filters = repository.last_filters.lock().expect("lock").clone().expect("filters");
    assert_eq!(filters.status.as_deref(), Some("DRAFTS"));
    assert!(filters.eligible_for_deletion_only);
}

#[tokio::test]
async fn assign_stock_action_returns_customer_drafts() {
    let repository = FakeQuoteRepository::default();
    let use_case = GetQuotesUseCase::new(repository.clone());

    use_case
        .execute_page(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            10,
            None,
            None,
            Some("ASSIGN_STOCK".into()),
        )
        .await
        .expect("page");
    let filters = repository.last_filters.lock().expect("lock").clone().expect("filters");
    assert_eq!(filters.status.as_deref(), Some("CUSTOMER_DRAFT"));
    assert!(!filters.require_stock_assigned_customer_draft);
}

#[tokio::test]
async fn convert_action_requires_assigned_stock_for_customer_drafts() {
    let repository = FakeQuoteRepository::default();
    let use_case = GetQuotesUseCase::new(repository.clone());

    use_case
        .execute_page(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            10,
            None,
            None,
            Some("CONVERT_TO_INVOICE".into()),
        )
        .await
        .expect("page");
    let filters = repository.last_filters.lock().expect("lock").clone().expect("filters");
    assert_eq!(filters.status.as_deref(), Some("DRAFTS"));
    assert!(filters.require_stock_assigned_customer_draft);
}

#[tokio::test]
async fn rejects_unknown_action() {
    let use_case = GetQuotesUseCase::new(FakeQuoteRepository::default());
    let error = use_case
        .execute_page(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            10,
            None,
            None,
            Some("EXPLODE".into()),
        )
        .await
        .expect_err("invalid action");
    assert!(matches!(error, QuoteError::Validation(_)));
}
