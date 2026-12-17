use app::features::sales::invoices::invoices::domain::{
    entity::{
        invoice::{Invoice, InvoiceListFilters},
        invoice_line::InvoiceLine,
        invoice_line_allocation::InvoiceLineAllocation,
    },
    repository::invoice_repository::InvoiceRepository,
};
use app::features::sales::invoices::invoices::infrastructure::persistence::adapters::invoice_repository_adapter::InvoiceRepositoryAdapter;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::invoices::create_sales_fixture;
use crate::support::auth::admin_id;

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
