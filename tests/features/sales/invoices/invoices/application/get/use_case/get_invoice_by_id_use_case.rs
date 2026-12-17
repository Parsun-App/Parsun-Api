use app::features::sales::invoices::invoices::application::get::use_case::get_invoice_by_id_use_case::GetInvoiceByIdUseCase;
use app::features::sales::invoices::invoices::domain::exceptions::InvoiceError;
use app::features::sales::invoices::invoices::infrastructure::persistence::adapters::invoice_repository_adapter::InvoiceRepositoryAdapter;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::invoices::{create_draft_invoice, create_sales_fixture, parse_uuid};

#[laravel::test]
async fn gets_invoice_detail_through_use_case(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let id = parse_uuid(&invoice["id"], "invoice id");

    let detail = GetInvoiceByIdUseCase::new(InvoiceRepositoryAdapter::new())
        .execute(id)
        .await
        .expect("detail");
    assert_eq!(detail.id, id);
    assert_eq!(detail.customer_id, fixture.customer_id);
    assert_eq!(detail.lines.len(), 1);
    assert_eq!(detail.subtotal, 20.0);
    assert_eq!(detail.total, 20.0);

    let missing = GetInvoiceByIdUseCase::new(InvoiceRepositoryAdapter::new())
        .execute(Uuid::new_v4())
        .await
        .expect_err("missing");
    assert!(matches!(missing, InvoiceError::NotFound(_)));
}
