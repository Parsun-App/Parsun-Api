use app::features::portal::application::domain::entity::InvoiceBalance;
use app::features::portal::application::dto::request::PayPortalDebtRequest;
use app::features::portal::application::exceptions::portal_exception::PortalError;
use app::features::portal::application::operations::use_case::PayPortalAllDebtUseCase;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::FakePortalRepository;

#[tokio::test]
async fn validates_no_outstanding_debt_and_missing_method() {
    let repo = FakePortalRepository::new();
    let customer = Uuid::new_v4();
    let request = PayPortalDebtRequest {
        payment_method_id: None,
        reference_number: None,
        payment_date: Some("2026-12-16".into()),
        amount: None,
        use_balance: None,
        balance_amount: None,
        payment_splits: None,
    };
    let error = PayPortalAllDebtUseCase::new(repo.clone())
        .execute(customer, request)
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
    let error = PayPortalAllDebtUseCase::new(repo)
        .execute(
            customer,
            PayPortalDebtRequest {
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
}
