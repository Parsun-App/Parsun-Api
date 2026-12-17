use app::features::sales::quotes::domain::entity::{
    quote_allocation::QuoteAllocation,
    quote_line::{QuoteLine, WarehouseStockInfo},
};
use uuid::Uuid;

#[test]
fn create_computes_line_total_and_defaults() {
    let product_id = Uuid::new_v4();
    let line = QuoteLine::create(
        product_id,
        "Harina".into(),
        "P-001".into(),
        Some(Uuid::new_v4()),
        3.0,
        12.5,
    );

    assert_eq!(line.product_id(), product_id);
    assert_eq!(line.quantity(), 3.0);
    assert_eq!(line.unit_price(), 12.5);
    assert_eq!(line.line_total(), 37.5);
    assert!(!line.sell_by_lot());
    assert_eq!(line.lot_type(), None);
    assert_eq!(line.units_per_lot(), None);
    assert_eq!(line.base_quantity(), 3.0);
    assert!(line.allocations().is_empty());
    assert!(line.warehouse_stocks().is_empty());
}

#[test]
fn apply_lot_sets_or_clears_lot_fields() {
    let mut line = QuoteLine::create(Uuid::new_v4(), "Harina".into(), "P-001".into(), None, 2.0, 10.0);

    line.apply_lot(true, Some("CAJA".into()), Some(12), 24.0);
    assert!(line.sell_by_lot());
    assert_eq!(line.lot_type(), Some("CAJA"));
    assert_eq!(line.units_per_lot(), Some(12));
    assert_eq!(line.base_quantity(), 24.0);

    line.apply_lot(false, Some("CAJA".into()), Some(12), 99.0);
    assert!(!line.sell_by_lot());
    assert_eq!(line.lot_type(), None);
    assert_eq!(line.units_per_lot(), None);
    assert_eq!(line.base_quantity(), 2.0);
}

#[test]
fn allocations_and_stocks_are_accumulated() {
    let product_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let mut line = QuoteLine::create(product_id, "Harina".into(), "P-001".into(), None, 2.0, 10.0);

    line.add_allocation(QuoteAllocation::create(
        product_id,
        warehouse_id,
        "Principal".into(),
        2.0,
    ));
    line.set_warehouse_stocks(vec![WarehouseStockInfo {
        warehouse_id,
        warehouse_name: "Principal".into(),
        available: 8.0,
    }]);

    assert_eq!(line.allocations().len(), 1);
    assert_eq!(line.allocations()[0].allocated_quantity(), 2.0);
    assert_eq!(line.warehouse_stocks().len(), 1);
    assert_eq!(line.warehouse_stocks()[0].available, 8.0);
}
