use app::features::portal::application::dto::request::ListPortalInvoicesQuery;
use app::features::portal::application::operations::use_case::ListPortalInvoicesUseCase;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::{FakePortalRepository, sample_invoice};

#[tokio::test]
async fn lists_all_customer_invoices_without_status_filter_and_computes_summary_debt() {
    let customer = Uuid::new_v4();
    let repo = FakePortalRepository::new();
    {
        let mut state = repo.state.borrow_mut();
        state.invoices.push(sample_invoice(
            Uuid::new_v4(),
            customer,
            "PENDING_PAYMENT",
            Decimal::from(100),
            Decimal::from(0),
        ));
        state.invoices.push(sample_invoice(
            Uuid::new_v4(),
            customer,
            "PARTIALLY_PAID",
            Decimal::from(80),
            Decimal::from(30),
        ));
        state.invoices.push(sample_invoice(
            Uuid::new_v4(),
            customer,
            "PAID",
            Decimal::from(50),
            Decimal::from(50),
        ));
        state.invoices.push(sample_invoice(
            Uuid::new_v4(),
            Uuid::new_v4(),
            "PENDING_PAYMENT",
            Decimal::from(999),
            Decimal::from(0),
        ));
    }

    let page = ListPortalInvoicesUseCase::new(repo.clone())
        .execute_page(
            customer,
            ListPortalInvoicesQuery {
                date_from: None,
                date_to: None,
                statuses: None,
                return_status: None,
                product_id: None,
                category_id: None,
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
    assert_eq!(page.content.len(), 3);

    let filtered = ListPortalInvoicesUseCase::new(repo.clone())
        .execute_page(
            customer,
            ListPortalInvoicesQuery {
                date_from: None,
                date_to: None,
                statuses: Some("PENDING_PAYMENT,PARTIALLY_PAID".into()),
                return_status: None,
                product_id: None,
                category_id: None,
                search: None,
                order_by: None,
                order_dir: None,
                page: Some(0),
                size: Some(10),
            },
        )
        .await
        .unwrap();
    assert_eq!(filtered.total_elements, 2);

    let summary = ListPortalInvoicesUseCase::new(repo)
        .get_summary(customer)
        .await
        .unwrap();
    assert_eq!(summary.pending_count, 2);
    assert_eq!(summary.total_debt, 150.0);
}
