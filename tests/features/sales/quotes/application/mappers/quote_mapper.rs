use app::features::sales::quotes::{
    application::mappers::quote_mapper::QuoteMapper,
    domain::entity::{
        quote::{Quote, QuoteListProjection},
        quote_allocation::QuoteAllocation,
        quote_line::QuoteLine,
    },
};
use uuid::Uuid;

#[test]
fn maps_detail_with_lines_allocations_and_stocks() {
    let product_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let category_id = Uuid::new_v4();
    let mut line = QuoteLine::create(
        product_id,
        "Harina".into(),
        "P-001".into(),
        Some(category_id),
        2.0,
        10.0,
    );
    line.add_allocation(QuoteAllocation::create(
        product_id,
        warehouse_id,
        "Principal".into(),
        2.0,
    ));
    line.set_warehouse_stocks(vec![
        app::features::sales::quotes::domain::entity::quote_line::WarehouseStockInfo {
            warehouse_id,
            warehouse_name: "Principal".into(),
            available: 6.0,
        },
    ]);
    let quote = Quote::create(
        "PRE-2026-0007".into(),
        Uuid::new_v4(),
        "Cliente".into(),
        "J-12345678-9".into(),
        Some(Uuid::new_v4()),
        Some("Gabriel".into()),
        Some("2026-12-31".into()),
        Some("Notas".into()),
        vec![line],
    )
    .expect("quote");

    let response = QuoteMapper::to_detail_response(&quote);

    assert_eq!(response.id, quote.id());
    assert_eq!(response.quote_number, "PRE-2026-0007");
    assert_eq!(response.status, "DRAFT");
    assert_eq!(response.subtotal, 20.0);
    assert_eq!(response.lines.len(), 1);
    assert_eq!(response.lines[0].product_code, "P-001");
    assert_eq!(response.lines[0].allocations.len(), 1);
    assert_eq!(response.lines[0].allocations[0].warehouse_name, "Principal");
    assert_eq!(response.lines[0].warehouse_stocks.len(), 1);
    assert_eq!(response.lines[0].warehouse_stocks[0].available, 6.0);
}

#[test]
fn maps_list_projection() {
    let projection = QuoteListProjection {
        id: Uuid::new_v4(),
        quote_number: "PRE-2026-0008".into(),
        customer_id: Uuid::new_v4(),
        customer_name: "Cliente".into(),
        customer_rif: "J-12345678-9".into(),
        status: "DRAFT".into(),
        expiry_date: Some("2026-12-31".into()),
        subtotal: 44.5,
        created_by: None,
        created_by_name: Some("Gabriel".into()),
        created_at: "2026-01-01T10:00:00".into(),
        updated_at: "2026-01-01T10:00:00".into(),
        stock_assigned: true,
    };

    let response = QuoteMapper::to_list_response(&projection);

    assert_eq!(response.id, projection.id);
    assert_eq!(response.quote_number, "PRE-2026-0008");
    assert_eq!(response.subtotal, 44.5);
    assert!(response.stock_assigned);
    assert_eq!(response.expiry_date.as_deref(), Some("2026-12-31"));
}
