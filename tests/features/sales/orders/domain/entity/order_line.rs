use app::features::sales::orders::domain::entity::{
    order_line::{OrderLine, WarehouseStockItem},
    order_line_allocation::OrderLineAllocation,
};
use uuid::Uuid;

#[test]
fn create_computes_total_and_exposes_lot_and_allocations() {
    let product_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let allocation = OrderLineAllocation::create(warehouse_id, 2.0);
    let line = OrderLine::create(
        product_id,
        "Harina".into(),
        "P-001".into(),
        None,
        2.0,
        11.5,
        true,
        Some("CAJA".into()),
        Some(10),
        20.0,
        vec![allocation.clone()],
    );

    assert_eq!(line.product_id(), product_id);
    assert_eq!(line.line_total(), 23.0);
    assert!(line.sell_by_lot());
    assert_eq!(line.lot_type(), Some("CAJA"));
    assert_eq!(line.units_per_lot(), Some(10));
    assert_eq!(line.base_quantity(), 20.0);
    assert_eq!(line.allocations().len(), 1);
    assert_eq!(line.allocations()[0].warehouse_id(), warehouse_id);
}

#[test]
fn reconstitute_and_warehouse_stocks() {
    let id = Uuid::new_v4();
    let product_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let mut line = OrderLine::reconstitute(
        id,
        product_id,
        "Harina".into(),
        "P-001".into(),
        None,
        2.0,
        11.5,
        23.0,
        false,
        None,
        None,
        2.0,
        Vec::new(),
    );
    line.set_warehouse_stocks(vec![WarehouseStockItem {
        warehouse_id,
        warehouse_code: "W-01".into(),
        warehouse_name: "Principal".into(),
        quantity: 9.0,
        reserved: 2.0,
        available: 7.0,
    }]);

    assert_eq!(line.id(), id);
    assert_eq!(line.warehouse_stocks().len(), 1);
    assert_eq!(line.warehouse_stocks()[0].available, 7.0);
}
