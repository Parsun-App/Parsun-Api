use app::features::sales::quotes::domain::entity::quote_allocation::QuoteAllocation;
use uuid::Uuid;

#[test]
fn create_generates_identity_and_preserves_fields() {
    let product_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let allocation = QuoteAllocation::create(product_id, warehouse_id, "Principal".into(), 4.5);

    assert!(!allocation.id().is_nil());
    assert_eq!(allocation.product_id(), product_id);
    assert_eq!(allocation.warehouse_id(), warehouse_id);
    assert_eq!(allocation.warehouse_name(), "Principal");
    assert_eq!(allocation.allocated_quantity(), 4.5);
}

#[test]
fn reconstitute_keeps_given_id() {
    let id = Uuid::new_v4();
    let product_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let allocation = QuoteAllocation::reconstitute(id, product_id, warehouse_id, "Secundario".into(), 2.0);

    assert_eq!(allocation.id(), id);
    assert_eq!(allocation.product_id(), product_id);
    assert_eq!(allocation.warehouse_id(), warehouse_id);
    assert_eq!(allocation.warehouse_name(), "Secundario");
    assert_eq!(allocation.allocated_quantity(), 2.0);
}
