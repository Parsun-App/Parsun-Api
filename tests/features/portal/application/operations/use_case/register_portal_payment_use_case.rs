use app::features::portal::application::dto::request::RegisterPortalPaymentRequest;
use app::features::portal::application::exceptions::portal_exception::PortalError;
use app::features::portal::application::operations::use_case::RegisterPortalPaymentUseCase;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::FakePortalRepository;

#[tokio::test]
async fn validates_required_fields() {
    let repo = FakePortalRepository::new();
    let use_case = RegisterPortalPaymentUseCase::new(repo);
    let customer = Uuid::new_v4();
    let error = use_case
        .execute(
            customer,
            RegisterPortalPaymentRequest {
                invoice_id: None,
                amount: None,
                payment_method_id: None,
                payment_date: None,
                reference_number: None,
                notes: None,
                payment_splits: None,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Validation(_)));

    let error = use_case
        .execute(
            customer,
            RegisterPortalPaymentRequest {
                invoice_id: Some(Uuid::new_v4()),
                amount: Some(Decimal::from(10)),
                payment_method_id: None,
                payment_date: Some("2026-12-16".into()),
                reference_number: Some("REF".into()),
                notes: None,
                payment_splits: None,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Validation(_)));
}
