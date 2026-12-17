use app::features::portal::application::exceptions::portal_exception::PortalError;
use app::features::portal::application::operations::use_case::GetPortalQuoteUseCase;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::{FakePortalRepository, sample_quote};

#[tokio::test]
async fn returns_own_quote_and_enforces_ownership() {
    let customer = Uuid::new_v4();
    let other = Uuid::new_v4();
    let quote_id = Uuid::new_v4();
    let repo = FakePortalRepository::new();
    repo.state
        .borrow_mut()
        .quotes
        .push(sample_quote(quote_id, customer, "CUSTOMER_DRAFT"));

    assert!(
        GetPortalQuoteUseCase::new(repo.clone())
            .execute(customer, quote_id)
            .await
            .is_ok()
    );
    assert!(matches!(
        GetPortalQuoteUseCase::new(repo.clone()).execute(other, quote_id).await,
        Err(PortalError::Forbidden(_))
    ));
    assert!(matches!(
        GetPortalQuoteUseCase::new(repo).execute(customer, Uuid::new_v4()).await,
        Err(PortalError::NotFound(_))
    ));
}
