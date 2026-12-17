use app::features::sales::orders::{
    application::mappers::order_mapper::OrderMapper,
    domain::entity::{
        order::{Order, OrderListProjection},
        order_line::OrderLine,
        order_line_allocation::OrderLineAllocation,
    },
};
use uuid::Uuid;

#[test]
fn maps_detail_with_allocations_and_credit_fields() {
    let product_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let allocation = OrderLineAllocation::reconstitute(
        Uuid::new_v4(),
        warehouse_id,
        Some("W-01".into()),
        Some("Principal".into()),
        2.0,
        8.0,
    );
    let line = OrderLine::create(
        product_id,
        "Harina".into(),
        "P-001".into(),
        None,
        2.0,
        10.0,
        false,
        None,
        None,
        2.0,
        vec![allocation],
    );
    let order = Order::create(
        "ORD-2026-00001".into(),
        Uuid::new_v4(),
        "Cliente".into(),
        "J-12345678-9".into(),
        Some(Uuid::new_v4()),
        Some("Gabriel".into()),
        Some("Notas".into()),
        vec![line],
    )
    .expect("order");

    let response = OrderMapper::to_detail_response(&order, 500.0, 450.0);
    assert_eq!(response.order_number, "ORD-2026-00001");
    assert_eq!(response.subtotal, 20.0);
    assert_eq!(response.credit_limit, 500.0);
    assert_eq!(response.available_credit, 450.0);
    assert_eq!(response.lines.len(), 1);
    assert_eq!(response.lines[0].warehouse_allocations.len(), 1);
    assert_eq!(response.lines[0].warehouse_allocations[0].allocated, 2.0);
    assert_eq!(
        response.lines[0].warehouse_allocations[0].warehouse_code.as_deref(),
        Some("W-01")
    );
}

#[test]
fn maps_list_projection() {
    let id = Uuid::new_v4();
    let projection = OrderListProjection {
        id,
        order_number: "ORD-2026-00002".into(),
        customer_id: Uuid::new_v4(),
        customer_name: "Cliente".into(),
        status: "CONFIRMED".into(),
        subtotal: 30.0,
        line_count: 2,
        invoice_id: None,
        created_at: "2026-01-01T10:00:00".into(),
        stock_assigned: true,
    };
    let response = OrderMapper::to_list_response(&projection);
    assert_eq!(response.id, id);
    assert_eq!(response.order_number, "ORD-2026-00002");
    assert_eq!(response.line_count, 2);
    assert!(response.stock_assigned);
}
