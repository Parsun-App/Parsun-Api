use app::features::portal::application::dto::request::{ListPortalPaymentsQuery, PaymentSummaryQuery};
use app::features::portal::application::operations::use_case::ListPortalPaymentsUseCase;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::{FakePortalRepository, sample_payment};

#[tokio::test]
async fn lists_payments_and_summarizes_applied_and_pending_totals() {
    let customer = Uuid::new_v4();
    let repo = FakePortalRepository::new();
    {
        let mut state = repo.state.borrow_mut();
        state
            .payments
            .push(sample_payment(Uuid::new_v4(), customer, "APPLIED", Decimal::from(100)));
        state
            .payments
            .push(sample_payment(Uuid::new_v4(), customer, "APPLIED", Decimal::from(50)));
        state
            .payments
            .push(sample_payment(Uuid::new_v4(), customer, "PENDING", Decimal::from(30)));
        state.payments.push(sample_payment(
            Uuid::new_v4(),
            Uuid::new_v4(),
            "APPLIED",
            Decimal::from(999),
        ));
    }

    let page = ListPortalPaymentsUseCase::new(repo.clone())
        .execute_page(
            customer,
            ListPortalPaymentsQuery {
                date_from: None,
                date_to: None,
                payment_type: None,
                status: None,
                search: None,
                order_by: None,
                order_dir: None,
                page: Some(0),
                size: Some(10),
            },
        )
        .await
        .unwrap();
    assert_eq!(page.total_elements, 3);

    let multi_status = ListPortalPaymentsUseCase::new(repo.clone())
        .execute_page(
            customer,
            ListPortalPaymentsQuery {
                date_from: None,
                date_to: None,
                payment_type: None,
                status: Some("APPLIED,PENDING".into()),
                search: None,
                order_by: None,
                order_dir: None,
                page: Some(0),
                size: Some(10),
            },
        )
        .await
        .unwrap();
    assert_eq!(multi_status.total_elements, 3);

    let applied_only = ListPortalPaymentsUseCase::new(repo.clone())
        .execute_page(
            customer,
            ListPortalPaymentsQuery {
                date_from: None,
                date_to: None,
                payment_type: None,
                status: Some("APPLIED".into()),
                search: None,
                order_by: None,
                order_dir: None,
                page: Some(0),
                size: Some(10),
            },
        )
        .await
        .unwrap();
    assert_eq!(applied_only.total_elements, 2);

    let summary = ListPortalPaymentsUseCase::new(repo)
        .get_summary(
            customer,
            PaymentSummaryQuery {
                date_from: None,
                date_to: None,
                payment_type: None,
                status: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(summary.applied_total, 150.0);
    assert_eq!(summary.pending_total, 30.0);
    assert_eq!(summary.total_payments, 2);
}
