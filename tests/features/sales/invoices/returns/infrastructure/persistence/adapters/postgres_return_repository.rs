use app::features::sales::invoices::returns::domain::{
    entity::{
        r#return::{Return, ReturnListFilters},
        return_line::ReturnLine,
        return_line_allocation::ReturnLineAllocation,
    },
    repository::return_repository::ReturnRepository,
};
use app::features::sales::invoices::returns::infrastructure::persistence::adapters::postgres_return_repository::PostgresReturnRepository;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::invoices::{create_confirmed_credit_invoice, create_sales_fixture};
use crate::support::auth::admin_id;

#[laravel::test]
async fn saves_reads_lists_and_deletes_return(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = crate::invoices::parse_uuid(&invoice["id"], "invoice id");
    let invoice_line_id = crate::invoices::parse_uuid(&invoice["lines"][0]["id"], "line id");
    let repository = PostgresReturnRepository::new();

    let returned = Return::create(
        "RET-ADAPTER-0001".into(),
        invoice_id,
        fixture.customer_id,
        "MANUAL".into(),
        "Adapter return".into(),
        10.0,
        admin_id(),
        "Gabriel Administrator".into(),
        vec![ReturnLine::create(
            invoice_line_id,
            fixture.product_id,
            1.0,
            10.0,
            10.0,
            vec![ReturnLineAllocation::create(fixture.warehouse_id, 1.0)],
        )],
    )
    .expect("return");
    let saved = repository.save(&returned).await.expect("saved");
    assert_eq!(saved.id(), returned.id());
    assert_eq!(saved.return_number(), "RET-ADAPTER-0001");
    assert_eq!(saved.lines().len(), 1);
    assert_eq!(saved.lines()[0].allocations().len(), 1);

    let found = repository
        .find_by_id(returned.id())
        .await
        .expect("query")
        .expect("found");
    assert_eq!(found.invoice_id(), invoice_id);
    assert_eq!(found.lines()[0].allocations()[0].warehouse_id(), fixture.warehouse_id);

    let filters = ReturnListFilters {
        date_from: None,
        date_to: None,
        customer_id: Some(fixture.customer_id),
        invoice_id: Some(invoice_id),
        search: Some("RET-ADAPTER".into()),
        return_type: Some("MANUAL".into()),
        page: 0,
        size: 10,
        order_by: "createdAt".into(),
        order_dir: "desc".into(),
    };
    let (rows, total) = repository.find_page(&filters).await.expect("list");
    assert_eq!(total, 1);
    assert_eq!(rows[0].id, returned.id());
    assert_eq!(rows[0].line_count, 1);

    repository.delete(returned.id()).await.expect("delete");
    assert!(repository.find_by_id(returned.id()).await.expect("query").is_none());
}

#[laravel::test]
async fn generates_increasing_return_sequences(_app: Application) {
    let repository = PostgresReturnRepository::new();
    let year = 2400 + (Uuid::new_v4().as_u128() % 500) as i32;
    let first = repository.next_sequence_for_year(year).await.expect("first");
    let second = repository.next_sequence_for_year(year).await.expect("second");
    assert_eq!(second, first + 1);
}
