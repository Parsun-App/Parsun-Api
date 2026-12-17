use app::features::sales::invoices::invoices::application::list::use_case::get_invoices_use_case::GetInvoicesUseCase;
use app::features::sales::invoices::invoices::domain::{
    entity::{invoice::Invoice, invoice_line::InvoiceLine},
    exceptions::InvoiceError,
};
use uuid::Uuid;

use crate::invoices::invoices::domain::repository::invoice_repository::FakeInvoiceRepository;

fn invoice(payment_type: &str) -> Invoice {
    Invoice::create(
        "INV-2026-00001".into(),
        Uuid::new_v4(),
        "Customer".into(),
        "J-12345678-9".into(),
        Uuid::new_v4(),
        "Admin".into(),
        None,
        None,
        Vec::new(),
        Vec::new(),
        payment_type.into(),
        None,
        vec![InvoiceLine::create(
            Uuid::new_v4(),
            "Product".into(),
            "P001".into(),
            1.0,
            10.0,
            Vec::new(),
        )],
        "2026-01-01".into(),
        "2026-01-01".into(),
    )
    .expect("invoice")
}

#[tokio::test]
async fn defaults_status_filter_and_clamps_page_size() {
    let repository = FakeInvoiceRepository::with(vec![invoice("CREDIT")]);
    let page = GetInvoicesUseCase::new(repository.clone())
        .execute_page(
            None, None, None, None, None, None, None, None, None, None, -1, 500, None, None, None,
        )
        .await
        .expect("page");
    assert_eq!(page.number, 0);
    assert_eq!(page.size, 100);
    assert_eq!(page.total_elements, 1);
    let filters = repository.last_filters().expect("filters");
    assert_eq!(
        filters.statuses.as_deref(),
        Some("DRAFT,PENDING_PAYMENT,PARTIALLY_PAID")
    );
    assert_eq!(filters.order_by, "createdAt");
    assert_eq!(filters.order_dir, "desc");
}

#[tokio::test]
async fn resolves_action_statuses_and_rejects_unknown_action() {
    let repository = FakeInvoiceRepository::with(vec![invoice("CREDIT")]);
    let use_case = GetInvoicesUseCase::new(repository.clone());
    let all = use_case
        .execute_page(
            None,
            None,
            None,
            Some(vec!["ALL".into()]),
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            10,
            None,
            None,
            Some("DUPLICATE".into()),
        )
        .await
        .expect("duplicate action");
    assert_eq!(all.total_elements, 1);
    let filters = repository.last_filters().expect("filters");
    assert!(filters.statuses.as_deref().unwrap_or("").contains("PAID"));

    use_case
        .execute_page(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            10,
            None,
            None,
            Some("UNKNOWN".into()),
        )
        .await
        .expect_err("unknown action");
    let error = use_case
        .execute_page(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            10,
            None,
            None,
            Some("UNKNOWN".into()),
        )
        .await
        .expect_err("unknown action");
    assert!(matches!(error, InvoiceError::Validation(_)));
}
