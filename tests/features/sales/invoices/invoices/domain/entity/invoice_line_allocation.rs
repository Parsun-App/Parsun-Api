use app::features::sales::invoices::invoices::domain::entity::invoice_line_allocation::InvoiceLineAllocation;
use uuid::Uuid;

#[test]
fn create_sets_defaults() {
    let warehouse_id = Uuid::new_v4();
    let allocation = InvoiceLineAllocation::create(warehouse_id, 4.0);
    assert!(!allocation.id().is_nil());
    assert_eq!(allocation.warehouse_id(), warehouse_id);
    assert_eq!(allocation.warehouse_code(), None);
    assert_eq!(allocation.warehouse_name(), None);
    assert_eq!(allocation.allocated(), 4.0);
    assert_eq!(allocation.available(), 0.0);
}

#[test]
fn reconstitute_restores_all_fields() {
    let id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let allocation =
        InvoiceLineAllocation::reconstitute(id, warehouse_id, Some("WH1".into()), Some("Main".into()), 3.0, 7.0);
    assert_eq!(allocation.id(), id);
    assert_eq!(allocation.warehouse_id(), warehouse_id);
    assert_eq!(allocation.warehouse_code(), Some("WH1"));
    assert_eq!(allocation.warehouse_name(), Some("Main"));
    assert_eq!(allocation.allocated(), 3.0);
    assert_eq!(allocation.available(), 7.0);
}
