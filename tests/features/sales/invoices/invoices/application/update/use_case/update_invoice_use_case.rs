use app::features::sales::invoices::invoices::application::update::request::update_invoice_request::{
    InvoiceLineRequest, UpdateInvoiceRequest, WarehouseAllocationRequest,
};
use app::features::sales::invoices::invoices::application::update::use_case::update_invoice_use_case::UpdateInvoiceUseCase;
use app::features::sales::invoices::invoices::infrastructure::persistence::adapters::invoice_repository_adapter::InvoiceRepositoryAdapter;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::invoices::{create_draft_invoice, create_sales_fixture, parse_uuid};
use crate::support::auth::admin_token;

#[laravel::test]
async fn updates_invoice_through_use_case(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let id = parse_uuid(&invoice["id"], "invoice id");

    let response = UpdateInvoiceUseCase::new(InvoiceRepositoryAdapter::new())
        .execute(
            id,
            UpdateInvoiceRequest {
                payment_type: Some("CASH".into()),
                notes: Some("Updated".into()),
                issue_date: Some("2026-04-01".into()),
                lines: Some(vec![InvoiceLineRequest {
                    product_id: Some(fixture.product_id),
                    quantity: Some(4.0),
                    unit_price: Some(2.5),
                    warehouse_allocations: Some(vec![WarehouseAllocationRequest {
                        warehouse_id: Some(fixture.warehouse_id),
                        allocated: Some(4.0),
                    }]),
                }]),
            },
        )
        .await
        .expect("updated");
    assert_eq!(response.payment_type, "CASH");
    assert_eq!(response.notes.as_deref(), Some("Updated"));
    assert_eq!(response.subtotal, 10.0);
    assert_eq!(response.issue_date, "2026-04-01");

    app.put(&format!("/api/invoices/{id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok();
    let error = UpdateInvoiceUseCase::new(InvoiceRepositoryAdapter::new())
        .execute(
            id,
            UpdateInvoiceRequest {
                payment_type: Some("CASH".into()),
                notes: None,
                issue_date: None,
                lines: Some(vec![InvoiceLineRequest {
                    product_id: Some(fixture.product_id),
                    quantity: Some(1.0),
                    unit_price: Some(1.0),
                    warehouse_allocations: Some(vec![WarehouseAllocationRequest {
                        warehouse_id: Some(fixture.warehouse_id),
                        allocated: Some(1.0),
                    }]),
                }]),
            },
        )
        .await
        .expect_err("non draft");
    assert!(matches!(
        error,
        app::features::sales::invoices::invoices::domain::exceptions::InvoiceError::InvalidState(_)
    ));
    let _ = Uuid::new_v4();
}
