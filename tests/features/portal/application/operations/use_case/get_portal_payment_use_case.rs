use app::features::portal::application::exceptions::portal_exception::PortalError;
use app::features::portal::application::operations::use_case::GetPortalPaymentUseCase;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::{FakePortalRepository, sample_payment};

#[tokio::test]
async fn returns_own_payment_and_enforces_ownership() {
    let customer = Uuid::new_v4();
    let other = Uuid::new_v4();
    let payment_id = Uuid::new_v4();
    let repo = FakePortalRepository::new();
    repo.state
        .borrow_mut()
        .payments
        .push(sample_payment(payment_id, customer, "PENDING", Decimal::from(20)));

    assert!(
        GetPortalPaymentUseCase::new(repo.clone())
            .execute(customer, payment_id)
            .await
            .is_ok()
    );
    assert!(matches!(
        GetPortalPaymentUseCase::new(repo.clone())
            .execute(other, payment_id)
            .await,
        Err(PortalError::Forbidden(_))
    ));
    assert!(matches!(
        GetPortalPaymentUseCase::new(repo)
            .execute(customer, Uuid::new_v4())
            .await,
        Err(PortalError::Validation(_))
    ));
}
