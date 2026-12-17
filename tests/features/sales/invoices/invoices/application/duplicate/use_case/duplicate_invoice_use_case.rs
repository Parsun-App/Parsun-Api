use app::features::sales::invoices::invoices::application::duplicate::use_case::duplicate_invoice_use_case::DuplicateInvoiceUseCase;
use app::features::sales::invoices::invoices::infrastructure::persistence::adapters::invoice_repository_adapter::InvoiceRepositoryAdapter;
use laravel::testing::prelude::*;

use crate::invoices::{create_draft_invoice, create_sales_fixture, parse_uuid};

#[laravel::test]
async fn duplicates_invoice_through_use_case(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let original = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let id = parse_uuid(&original["id"], "invoice id");

    let copy = DuplicateInvoiceUseCase::new(InvoiceRepositoryAdapter::new())
        .execute(id, None)
        .await
        .expect("duplicate");
    assert_ne!(copy.id.to_string(), original["id"].as_str().unwrap());
    assert_eq!(copy.status, "DRAFT");
    assert_eq!(copy.customer_id, fixture.customer_id);
    assert_eq!(copy.subtotal, 20.0);
    assert_eq!(copy.lines.len(), 1);

    let missing = DuplicateInvoiceUseCase::new(InvoiceRepositoryAdapter::new())
        .execute(uuid::Uuid::new_v4(), None)
        .await
        .expect_err("missing");
    assert!(matches!(
        missing,
        app::features::sales::invoices::invoices::domain::exceptions::InvoiceError::NotFound(_)
    ));
}
