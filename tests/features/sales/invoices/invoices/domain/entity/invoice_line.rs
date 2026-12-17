use app::features::sales::invoices::invoices::domain::entity::{
    invoice_line::{InvoiceLine, InvoiceWarehouseStock},
    invoice_line_allocation::InvoiceLineAllocation,
};
use uuid::Uuid;

#[test]
fn create_computes_line_total_and_defaults() {
    let product_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let line = InvoiceLine::create(
        product_id,
        "Harina".into(),
        "P001".into(),
        3.0,
        4.5,
        vec![InvoiceLineAllocation::create(warehouse_id, 3.0)],
    );
    assert_eq!(line.product_id(), product_id);
    assert_eq!(line.quantity(), 3.0);
    assert_eq!(line.returned_quantity(), 0.0);
    assert_eq!(line.line_total(), 13.5);
    assert!(!line.sell_by_lot());
    assert_eq!(line.base_quantity(), 3.0);
    assert_eq!(line.allocations().len(), 1);
    assert_eq!(line.allocations()[0].warehouse_id(), warehouse_id);
}

#[test]
fn apply_lot_sets_and_clears_lot_fields() {
    let mut line = InvoiceLine::create(Uuid::new_v4(), "Product".into(), "P002".into(), 2.0, 10.0, Vec::new());
    line.apply_lot(true, Some("WEIGHT".into()), Some(12), 24.0);
    assert!(line.sell_by_lot());
    assert_eq!(line.lot_type(), Some("WEIGHT"));
    assert_eq!(line.units_per_lot(), Some(12));
    assert_eq!(line.base_quantity(), 24.0);

    line.apply_lot(false, Some("WEIGHT".into()), Some(12), 99.0);
    assert!(!line.sell_by_lot());
    assert_eq!(line.lot_type(), None);
    assert_eq!(line.units_per_lot(), None);
    assert_eq!(line.base_quantity(), 2.0);
}

#[test]
fn reconstitute_restores_fields_and_warehouse_stocks() {
    let id = Uuid::new_v4();
    let product_id = Uuid::new_v4();
    let mut line = InvoiceLine::reconstitute(
        id,
        product_id,
        "Product".into(),
        "P003".into(),
        5.0,
        1.0,
        2.0,
        10.0,
        true,
        Some("UNIT".into()),
        Some(6),
        30.0,
        Vec::new(),
    );
    assert_eq!(line.id(), id);
    assert_eq!(line.returned_quantity(), 1.0);
    assert_eq!(line.line_total(), 10.0);
    assert_eq!(line.base_quantity(), 30.0);

    let warehouse_id = Uuid::new_v4();
    line.set_warehouse_stocks(vec![InvoiceWarehouseStock {
        warehouse_id,
        warehouse_code: "WH1".into(),
        warehouse_name: "Main".into(),
        quantity: 10.0,
        reserved: 2.0,
        available: 8.0,
    }]);
    assert_eq!(line.warehouse_stocks().len(), 1);
    assert_eq!(line.warehouse_stocks()[0].warehouse_id, warehouse_id);
    assert_eq!(line.warehouse_stocks()[0].available, 8.0);
}
