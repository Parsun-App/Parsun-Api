use app::features::portal::application::exceptions::portal_exception::PortalError;
use app::features::portal::application::operations::use_case::GetPortalOrderUseCase;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::{FakePortalRepository, sample_order};

#[tokio::test]
async fn returns_own_order_and_enforces_ownership() {
    let customer = Uuid::new_v4();
    let other = Uuid::new_v4();
    let order_id = Uuid::new_v4();
    let repo = FakePortalRepository::new();
    repo.state
        .borrow_mut()
        .orders
        .push(sample_order(order_id, customer, "CUSTOMER_DRAFT"));

    assert!(
        GetPortalOrderUseCase::new(&repo)
            .execute(customer, order_id)
            .await
            .is_ok()
    );
    assert!(matches!(
        GetPortalOrderUseCase::new(&repo).execute(other, order_id).await,
        Err(PortalError::Forbidden(_))
    ));
    assert!(matches!(
        GetPortalOrderUseCase::new(&repo)
            .execute(customer, Uuid::new_v4())
            .await,
        Err(PortalError::NotFound(_))
    ));
}
