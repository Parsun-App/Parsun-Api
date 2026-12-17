use app::features::sales::invoices::domain::{
    entity::{
        invoice::{Invoice, InvoiceListFilters},
        invoice_line::InvoiceLine,
        invoice_line_allocation::InvoiceLineAllocation,
    },
    repository::invoice_repository::InvoiceRepository,
};
use app::features::sales::invoices::infrastructure::persistence::adapters::invoice_repository_adapter::InvoiceRepositoryAdapter;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::invoices::{create_confirmed_credit_invoice, create_sales_fixture, parse_uuid};
use crate::support::auth::{admin_id, admin_token};

#[laravel::test]
async fn saves_reads_updates_and_deletes_invoice_with_lines(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let repository = InvoiceRepositoryAdapter::new();
    let line = InvoiceLine::create(
        fixture.product_id,
        fixture.product_name.clone(),
        fixture.product_code.clone(),
        2.0,
        10.0,
        vec![InvoiceLineAllocation::create(fixture.warehouse_id, 2.0)],
    );
    let mut invoice = Invoice::create(
        "INV-ADAPTER-00001".into(),
        fixture.customer_id,
        fixture.customer_name.clone(),
        fixture.customer_rif.clone(),
        admin_id(),
        "Gabriel Administrator".into(),
        None,
        None,
        Vec::new(),
        Vec::new(),
        "CASH".into(),
        Some("Adapter notes".into()),
        vec![line],
        "2026-01-01".into(),
        "2026-01-31".into(),
    )
    .expect("invoice");

    let saved = repository.save(&invoice).await.expect("saved");
    assert_eq!(saved.id(), invoice.id());

    let found = repository
        .find_by_id(invoice.id())
        .await
        .expect("query")
        .expect("found");
    assert_eq!(found.invoice_number(), "INV-ADAPTER-00001");
    assert_eq!(found.customer_name(), fixture.customer_name);
    assert_eq!(found.subtotal(), 20.0);
    assert_eq!(found.lines().len(), 1);
    assert_eq!(found.lines()[0].allocations().len(), 1);
    assert_eq!(found.lines()[0].allocations()[0].warehouse_id(), fixture.warehouse_id);

    invoice.confirm().expect("confirm");
    let updated = repository.save(&invoice).await.expect("updated");
    assert_eq!(updated.status(), "PAID");

    let filters = InvoiceListFilters {
        date_from: None,
        date_to: None,
        customer_id: Some(fixture.customer_id),
        statuses: Some("PAID".into()),
        search: Some(fixture.customer_name.clone()),
        return_status: None,
        due_status: None,
        payment_type: Some("CASH".into()),
        product_id: Some(fixture.product_id),
        category_id: Some(fixture.category_id),
        page: 0,
        size: 10,
        order_by: "createdAt".into(),
        order_dir: "desc".into(),
    };
    let (rows, total) = repository.find_page(&filters).await.expect("list");
    assert_eq!(total, 1);
    assert_eq!(rows[0].id, invoice.id());
    assert_eq!(rows[0].line_count, 1);

    repository.delete_by_id(invoice.id()).await.expect("delete");
    assert!(repository.find_by_id(invoice.id()).await.expect("query").is_none());
}

#[laravel::test]
async fn generates_increasing_sequences_per_year(_app: Application) {
    let repository = InvoiceRepositoryAdapter::new();
    let year = 2400 + (Uuid::new_v4().as_u128() % 500) as i32;
    let first = repository.next_sequence_for_year(year).await.expect("first");
    let second = repository.next_sequence_for_year(year).await.expect("second");
    assert_eq!(second, first + 1);
}


#[laravel::test]
async fn find_by_id_loads_credit_debit_notes_and_returns(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = parse_uuid(&invoice["id"], "invoice id");
    let line_id = invoice["lines"][0]["id"].as_str().expect("line id").to_owned();

    app.post(&format!("/api/invoices/{invoice_id}/credit-notes"))
        .token(admin_token())
        .json(json!({ "amount": 1.0, "reason": "Credit" }))
        .await
        .assert_created();
    app.post(&format!("/api/invoices/{invoice_id}/debit-notes"))
        .token(admin_token())
        .json(json!({ "amount": 0.5, "reason": "Debit" }))
        .await
        .assert_created();
    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(json!({
            "returnType": "MANUAL",
            "reason": "Broken",
            "lines": [{
                "invoiceLineId": line_id,
                "productId": fixture.product_id,
                "quantity": 1.0,
                "unitPrice": 10.0,
                "subtotal": 10.0,
                "allocations": [{ "warehouseId": fixture.warehouse_id, "allocated": 1.0 }]
            }]
        }))
        .await
        .assert_created();

    let found = InvoiceRepositoryAdapter::new()
        .find_by_id(invoice_id)
        .await
        .expect("query")
        .expect("found");
    assert_eq!(found.credit_notes().len(), 1);
    assert_eq!(found.debit_notes().len(), 1);
    assert_eq!(found.returns().len(), 1);
    assert_eq!(found.credit_notes()[0].amount(), 1.0);
    assert_eq!(found.debit_notes()[0].amount(), 0.5);
    assert_eq!(found.returns()[0].lines().len(), 1);
}
