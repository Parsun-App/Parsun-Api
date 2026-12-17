use app::features::portal::application::exceptions::portal_exception::PortalError;
use app::features::portal::application::operations::use_case::GetPortalInvoiceUseCase;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::{FakePortalRepository, sample_invoice};

#[tokio::test]
async fn returns_own_invoice_and_enforces_ownership() {
    let customer = Uuid::new_v4();
    let other = Uuid::new_v4();
    let invoice_id = Uuid::new_v4();
    let repo = FakePortalRepository::new();
    repo.state.borrow_mut().invoices.push(sample_invoice(
        invoice_id,
        customer,
        "PENDING_PAYMENT",
        Decimal::from(100),
        Decimal::from(0),
    ));

    assert!(
        GetPortalInvoiceUseCase::new(repo.clone())
            .execute(customer, invoice_id)
            .await
            .is_ok()
    );
    assert!(matches!(
        GetPortalInvoiceUseCase::new(repo.clone())
            .execute(other, invoice_id)
            .await,
        Err(PortalError::Forbidden(_))
    ));
    assert!(matches!(
        GetPortalInvoiceUseCase::new(repo)
            .execute(customer, Uuid::new_v4())
            .await,
        Err(PortalError::NotFound(_))
    ));
}
