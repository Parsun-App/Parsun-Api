use app::features::sales::invoices::returns::domain::entity::{
    return_line::ReturnLine, return_line_allocation::ReturnLineAllocation,
};
use uuid::Uuid;

#[test]
fn create_preserves_values_and_allocations() {
    let invoice_line_id = Uuid::new_v4();
    let product_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let line = ReturnLine::create(
        invoice_line_id,
        product_id,
        2.0,
        10.0,
        20.0,
        vec![ReturnLineAllocation::create(warehouse_id, 2.0)],
    );
    assert_eq!(line.invoice_line_id(), invoice_line_id);
    assert_eq!(line.product_id(), product_id);
    assert_eq!(line.quantity(), 2.0);
    assert_eq!(line.unit_price(), 10.0);
    assert_eq!(line.subtotal(), 20.0);
    assert_eq!(line.allocations().len(), 1);
    assert_eq!(line.allocations()[0].warehouse_id(), warehouse_id);
    assert_eq!(line.allocations()[0].allocated(), 2.0);
}
