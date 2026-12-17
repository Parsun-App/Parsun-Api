use app::features::procurement::purchases::domain::{
    entity::{purchase_line::PurchaseLine, purchase_line_allocation::PurchaseLineAllocation},
    exceptions::PurchaseError,
    valueobjects::purchase_line_id::PurchaseLineId,
};
use uuid::Uuid;

#[test]
fn create_validates_inputs_and_computes_line_total() {
    let product_id = Uuid::new_v4();
    let allocation = PurchaseLineAllocation::create(Uuid::new_v4(), 2.0).expect("allocation");
    let line = PurchaseLine::create(product_id, "Harina", "P-001", 2.0, 7.5, vec![allocation]).expect("line");

    assert_eq!(line.product_id(), product_id);
    assert_eq!(line.product_name(), "Harina");
    assert_eq!(line.product_code(), "P-001");
    assert_eq!(line.quantity(), 2.0);
    assert_eq!(line.unit_cost(), 7.5);
    assert_eq!(line.line_total(), 15.0);
    assert!(!line.sell_by_lot());
    assert_eq!(line.base_quantity(), 2.0);
    assert_eq!(line.allocations().len(), 1);

    let error = PurchaseLine::create(product_id, "Harina", "P-001", 0.0, 1.0, vec![]).expect_err("qty");
    assert!(matches!(error, PurchaseError::Validation(_)));
    let error = PurchaseLine::create(product_id, "Harina", "P-001", 1.0, -1.0, vec![]).expect_err("cost");
    assert!(matches!(error, PurchaseError::Validation(_)));
    let zero_cost = PurchaseLine::create(product_id, "Harina", "P-001", 1.0, 0.0, vec![]).expect("zero cost");
    assert_eq!(zero_cost.line_total(), 0.0);
}

#[test]
fn apply_lot_toggles_fields_and_base_quantity() {
    let product_id = Uuid::new_v4();
    let mut line = PurchaseLine::create(product_id, "Harina", "P-001", 2.0, 5.0, vec![]).expect("line");
    line.apply_lot(true, Some("CAJA".into()), Some(12), Some(24.0));
    assert!(line.sell_by_lot());
    assert_eq!(line.lot_type(), Some("CAJA"));
    assert_eq!(line.units_per_lot(), Some(12));
    assert_eq!(line.base_quantity(), 24.0);

    line.apply_lot(false, Some("CAJA".into()), Some(12), Some(99.0));
    assert!(!line.sell_by_lot());
    assert_eq!(line.lot_type(), None);
    assert_eq!(line.units_per_lot(), None);
    assert_eq!(line.base_quantity(), 2.0);
}

#[test]
fn reconstitute_preserves_fields() {
    let id = PurchaseLineId::new(Uuid::new_v4());
    let product_id = Uuid::new_v4();
    let line = PurchaseLine::reconstitute(
        id,
        product_id,
        "Harina".into(),
        "P-001".into(),
        3.0,
        4.0,
        12.0,
        true,
        Some("CAJA".into()),
        Some(6),
        18.0,
        Vec::new(),
    );
    assert_eq!(line.id(), id);
    assert_eq!(line.product_id(), product_id);
    assert_eq!(line.line_total(), 12.0);
    assert!(line.sell_by_lot());
    assert_eq!(line.base_quantity(), 18.0);
}
