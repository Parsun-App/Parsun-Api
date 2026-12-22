use app::features::portal::application::domain::entity::InvoiceBalance;
use app::features::portal::application::dto::request::PayPortalPartialDebtRequest;
use app::features::portal::application::exceptions::portal_exception::PortalError;
use app::features::portal::application::operations::use_case::PayPortalPartialDebtUseCase;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::FakePortalRepository;

#[tokio::test]
async fn validates_amount_and_outstanding_bounds() {
    let repo = FakePortalRepository::new();
    let customer = Uuid::new_v4();
    let use_case = PayPortalPartialDebtUseCase::new(repo.clone());
    let error = use_case
        .execute(
            customer,
            PayPortalPartialDebtRequest {
                payment_method_id: None,
                reference_number: None,
                payment_date: Some("2026-12-16".into()),
                amount: None,
                use_balance: None,
                balance_amount: None,
                payment_splits: None,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Validation(_)));

    repo.state.borrow_mut().balances.push((
        customer,
        InvoiceBalance {
            invoice_id: Uuid::new_v4(),
            issue_date: "2026-12-16".into(),
            remaining_amount: Decimal::from(50),
        },
    ));
    let error = use_case
        .execute(
            customer,
            PayPortalPartialDebtRequest {
                payment_method_id: Some(Uuid::new_v4()),
                reference_number: None,
                payment_date: Some("2026-12-16".into()),
                amount: Some(Decimal::from(80)),
                use_balance: None,
                balance_amount: None,
                payment_splits: None,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Validation(_)));
}
