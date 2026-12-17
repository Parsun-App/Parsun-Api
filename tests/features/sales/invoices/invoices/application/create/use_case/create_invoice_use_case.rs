use app::features::sales::invoices::invoices::application::create::request::create_invoice_request::{
    CreateInvoiceRequest, InvoiceLineRequest, WarehouseAllocationRequest,
};
use app::features::sales::invoices::invoices::application::create::use_case::create_invoice_use_case::CreateInvoiceUseCase;
use app::features::sales::invoices::invoices::domain::exceptions::InvoiceError;
use app::features::sales::invoices::invoices::infrastructure::persistence::adapters::invoice_repository_adapter::InvoiceRepositoryAdapter;
use laravel::testing::prelude::*;

use crate::invoices::create_sales_fixture;
use crate::support::auth::admin_id;

fn request(fixture: &crate::invoices::SalesFixture) -> CreateInvoiceRequest {
    CreateInvoiceRequest {
        order_id: None,
        order_ids: None,
        quote_ids: None,
        customer_id: Some(fixture.customer_id),
        created_by: None,
        payment_type: Some("credit".into()),
        notes: Some("Use case invoice".into()),
        use_balance: None,
        balance_amount: None,
        payment_method_id: None,
        confirmation_password: None,
        lines: Some(vec![InvoiceLineRequest {
            product_id: Some(fixture.product_id),
            quantity: Some(2.0),
            unit_price: Some(10.0),
            warehouse_allocations: Some(vec![WarehouseAllocationRequest {
                warehouse_id: Some(fixture.warehouse_id),
                allocated: Some(2.0),
            }]),
        }]),
        issue_date: Some("2026-03-01".into()),
    }
}

#[laravel::test]
async fn creates_invoice_directly_through_use_case(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let response = CreateInvoiceUseCase::new(InvoiceRepositoryAdapter::new())
        .execute(request(&fixture), admin_id())
        .await
        .expect("created");
    assert!(response.invoice_number.starts_with("INV-"));
    assert_eq!(response.status, "DRAFT");
    assert_eq!(response.payment_type, "CREDIT");
    assert_eq!(response.subtotal, 20.0);
    assert_eq!(response.issue_date, "2026-03-01");
    assert_eq!(response.due_date, "2026-03-31");
    assert_eq!(response.created_by_name, "Gabriel Administrator");
    assert_eq!(response.lines.len(), 1);
    app.assert_database_has("invoices", json!({ "id": response.id.to_string(), "status": "DRAFT" }))
        .await;
}

#[laravel::test]
async fn rejects_invalid_payment_type_before_persisting(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let mut payload = request(&fixture);
    payload.payment_type = Some("BITCOIN".into());
    let error = CreateInvoiceUseCase::new(InvoiceRepositoryAdapter::new())
        .execute(payload, admin_id())
        .await
        .expect_err("invalid payment type");
    assert!(matches!(error, InvoiceError::Validation(_)));
}
