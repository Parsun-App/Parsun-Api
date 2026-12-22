use app::features::portal::application::dto::request::PayPortalInvoiceRequest;
use app::features::portal::application::exceptions::portal_exception::PortalError;
use app::features::portal::application::operations::use_case::PayPortalInvoiceUseCase;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::{
    FakePortalRepository, sample_customer, sample_invoice,
};

#[tokio::test]
async fn enforces_ownership_and_validates_amount_and_date() {
    let repo = FakePortalRepository::new();
    let customer = Uuid::new_v4();
    let other = Uuid::new_v4();
    let invoice_id = Uuid::new_v4();
    {
        let mut state = repo.state.borrow_mut();
        state.customers.push(sample_customer(customer, "J-66666666-6", None));
        state.invoices.push(sample_invoice(
            invoice_id,
            customer,
            "PENDING_PAYMENT",
            Decimal::from(100),
            Decimal::from(0),
        ));
    }
    let use_case = PayPortalInvoiceUseCase::new(repo);

    assert!(matches!(
        use_case
            .execute(
                customer,
                Uuid::new_v4(),
                PayPortalInvoiceRequest {
                    payment_method_id: Some(Uuid::new_v4()),
                    reference_number: Some("REF".into()),
                    payment_date: Some("2026-12-16".into()),
                    amount: Some(Decimal::from(10)),
                    use_balance: None,
                    balance_amount: None,
                    payment_splits: None,
                },
            )
            .await,
        Err(PortalError::NotFound(_))
    ));

    assert!(matches!(
        use_case
            .execute(
                other,
                invoice_id,
                PayPortalInvoiceRequest {
                    payment_method_id: Some(Uuid::new_v4()),
                    reference_number: Some("REF".into()),
                    payment_date: Some("2026-12-16".into()),
                    amount: Some(Decimal::from(10)),
                    use_balance: None,
                    balance_amount: None,
                    payment_splits: None,
                },
            )
            .await,
        Err(PortalError::Forbidden(_))
    ));

    assert!(matches!(
        use_case
            .execute(
                customer,
                invoice_id,
                PayPortalInvoiceRequest {
                    payment_method_id: Some(Uuid::new_v4()),
                    reference_number: Some("REF".into()),
                    payment_date: Some("2026-12-16".into()),
                    amount: Some(Decimal::from(0)),
                    use_balance: None,
                    balance_amount: None,
                    payment_splits: None,
                },
            )
            .await,
        Err(PortalError::Validation(_))
    ));

    assert!(matches!(
        use_case
            .execute(
                customer,
                invoice_id,
                PayPortalInvoiceRequest {
                    payment_method_id: Some(Uuid::new_v4()),
                    reference_number: Some("REF".into()),
                    payment_date: None,
                    amount: Some(Decimal::from(10)),
                    use_balance: None,
                    balance_amount: None,
                    payment_splits: None,
                },
            )
            .await,
        Err(PortalError::Validation(_))
    ));
}
