use app::features::procurement::purchases::returns::domain::{
    entity::{purchase_return_line::PurchaseReturnLine, purchase_return_line_allocation::PurchaseReturnLineAllocation},
    exceptions::purchase_return_not_found_exception::PurchaseReturnError,
};
use uuid::Uuid;

#[test]
fn create_validates_quantity_and_cost_and_sums_allocations() {
    let purchase_line_id = Uuid::new_v4();
    let product_id = Uuid::new_v4();
    let allocations = vec![
        PurchaseReturnLineAllocation::create(Uuid::new_v4(), 1.5),
        PurchaseReturnLineAllocation::create(Uuid::new_v4(), 2.5),
    ];
    let line = PurchaseReturnLine::create(purchase_line_id, product_id, 4.0, 10.0, 40.0, allocations).expect("line");
    assert_eq!(line.purchase_line_id(), purchase_line_id);
    assert_eq!(line.product_id(), product_id);
    assert_eq!(line.quantity(), 4.0);
    assert_eq!(line.unit_cost(), 10.0);
    assert_eq!(line.subtotal(), 40.0);
    assert_eq!(line.allocated_total(), 4.0);

    let error = PurchaseReturnLine::create(purchase_line_id, product_id, 0.0, 10.0, 0.0, Vec::new()).expect_err("qty");
    assert!(matches!(error, PurchaseReturnError::Validation(_)));
    let error =
        PurchaseReturnLine::create(purchase_line_id, product_id, 1.0, -1.0, -1.0, Vec::new()).expect_err("cost");
    assert!(matches!(error, PurchaseReturnError::Validation(_)));
}

#[test]
fn reconstitute_preserves_fields() {
    let purchase_line_id = Uuid::new_v4();
    let product_id = Uuid::new_v4();
    let line = PurchaseReturnLine::reconstitute(purchase_line_id, product_id, 2.0, 5.0, 10.0, Vec::new());
    assert_eq!(line.purchase_line_id(), purchase_line_id);
    assert_eq!(line.product_id(), product_id);
    assert_eq!(line.allocated_total(), 0.0);
}
