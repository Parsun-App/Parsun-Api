use app::features::sales::invoices::application::returns::delete::use_case::delete_return_use_case::DeleteReturnUseCase;
use app::features::sales::invoices::domain::exceptions::ReturnError;
use app::features::sales::invoices::infrastructure::persistence::adapters::postgres_return_repository::PostgresReturnRepository;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::invoices::{create_confirmed_credit_invoice, create_sales_fixture, parse_uuid};
use crate::support::auth::{admin_id, admin_token};

#[laravel::test]
async fn deletes_return_and_recalculates_invoice_through_use_case(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id").to_owned();
    let invoice_uuid = parse_uuid(&invoice["id"], "invoice id");
    let line_id = invoice["lines"][0]["id"].as_str().expect("line id").to_owned();

    let response = app
        .post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(json!({
            "returnType": "MANUAL",
            "reason": "Damaged",
            "lines": [{
                "invoiceLineId": line_id,
                "productId": fixture.product_id,
                "quantity": 1.0,
                "unitPrice": 10.0,
                "subtotal": 10.0,
                "allocations": [{ "warehouseId": fixture.warehouse_id, "allocated": 1.0 }]
            }]
        }))
        .await;
    response.assert_created();
    let return_id = parse_uuid(&response.json()["id"], "return id");

    DeleteReturnUseCase::new(PostgresReturnRepository::new())
        .execute(invoice_uuid, return_id, admin_id(), "User")
        .await
        .expect("deleted");
    app.assert_database_missing("returns", json!({ "id": return_id.to_string() }))
        .await;
    app.assert_database_has("invoices", json!({ "id": invoice_id, "return_status": null }))
        .await;

    let error = DeleteReturnUseCase::new(PostgresReturnRepository::new())
        .execute(invoice_uuid, Uuid::new_v4(), admin_id(), "User")
        .await
        .expect_err("missing");
    assert!(matches!(error, ReturnError::NotFound(_)));
}
