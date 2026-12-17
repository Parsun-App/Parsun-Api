use app::features::sales::invoices::returns::application::create::request::create_return_request::{
    AllocationRequest, CreateReturnRequest, ReturnLineRequest,
};
use app::features::sales::invoices::returns::application::create::use_case::create_return_use_case::CreateReturnUseCase;
use app::features::sales::invoices::returns::infrastructure::persistence::adapters::postgres_return_repository::PostgresReturnRepository;
use laravel::testing::prelude::*;

use crate::invoices::{create_confirmed_credit_invoice, create_sales_fixture, parse_uuid};
use crate::support::auth::admin_id;

#[laravel::test]
async fn creates_return_through_use_case(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = parse_uuid(&invoice["id"], "invoice id");
    let invoice_line_id = parse_uuid(&invoice["lines"][0]["id"], "invoice line id");

    let response = CreateReturnUseCase::new(PostgresReturnRepository::new())
        .execute(
            CreateReturnRequest {
                invoice_id: Some(invoice_id),
                customer_id: Some(fixture.customer_id),
                return_type: Some("manual".into()),
                reason: Some("Broken".into()),
                lines: Some(vec![ReturnLineRequest {
                    invoice_line_id: Some(invoice_line_id),
                    product_id: Some(fixture.product_id),
                    quantity: Some(1.0),
                    unit_price: Some(10.0),
                    subtotal: Some(10.0),
                    reason: None,
                    allocations: Some(vec![AllocationRequest {
                        warehouse_id: Some(fixture.warehouse_id),
                        allocated: Some(1.0),
                    }]),
                }]),
            },
            admin_id(),
            "User",
        )
        .await
        .expect("return");
    assert!(response.return_number.starts_with("RET-"));
    assert_eq!(response.return_type, "MANUAL");
    assert_eq!(response.total, 10.0);
    assert_eq!(response.lines.len(), 1);
    app.assert_database_has(
        "invoices",
        json!({ "id": invoice_id.to_string(), "return_status": "PARTIAL" }),
    )
    .await;
}
