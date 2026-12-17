use app::features::inventory::warehouses::stock::domain::entity::stock_movement::StockMovement;
use app::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use app::features::inventory::warehouses::stock::domain::valueobjects::reference_type::ReferenceType;
use laravel::numeric::Decimal;
use uuid::Uuid;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

#[test]
fn create_without_reference_initializes_defaults() {
    let warehouse_id = Uuid::new_v4();
    let product_id = Uuid::new_v4();
    let movement = StockMovement::create(
        warehouse_id,
        product_id,
        MovementType::Entry,
        dec("10"),
        dec("2"),
        dec("12"),
        None,
        Some("batch-1".into()),
        Some("notes".into()),
    );
    assert_eq!(movement.warehouse_id(), warehouse_id);
    assert_eq!(movement.product_id(), product_id);
    assert_eq!(movement.movement_type(), MovementType::Entry);
    assert_eq!(movement.quantity(), dec("10"));
    assert_eq!(movement.previous_stock(), dec("2"));
    assert_eq!(movement.new_stock(), dec("12"));
    assert_eq!(movement.origin_movement_id(), None);
    assert_eq!(movement.transfer_batch_id(), Some("batch-1"));
    assert_eq!(movement.reference_type(), None);
    assert_eq!(movement.reference_id(), None);
    assert_eq!(movement.reference_number(), None);
    assert_eq!(movement.notes(), Some("notes"));
    assert!(movement.created_at().is_empty());
    assert!(!movement.id().is_nil());
}

#[test]
fn create_with_reference_sets_reference_fields() {
    let reference_id = Uuid::new_v4();
    let origin_id = Uuid::new_v4();
    let movement = StockMovement::create_with_reference(
        Uuid::new_v4(),
        Uuid::new_v4(),
        MovementType::SaleExit,
        dec("3"),
        dec("10"),
        dec("7"),
        Some(origin_id),
        Some("batch-2".into()),
        Some(ReferenceType::Invoice),
        Some(reference_id),
        Some("INV-1".into()),
        None,
    );
    assert_eq!(movement.origin_movement_id(), Some(origin_id));
    assert_eq!(movement.reference_type(), Some(ReferenceType::Invoice));
    assert_eq!(movement.reference_id(), Some(reference_id));
    assert_eq!(movement.reference_number(), Some("INV-1"));
}

#[test]
fn reconstitute_preserves_all_fields() {
    let id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let product_id = Uuid::new_v4();
    let reference_id = Uuid::new_v4();
    let origin_id = Uuid::new_v4();
    let movement = StockMovement::reconstitute(
        id,
        warehouse_id,
        product_id,
        MovementType::TransferIn,
        dec("4"),
        dec("1"),
        dec("5"),
        Some(origin_id),
        Some("batch".into()),
        Some(ReferenceType::Transfer),
        Some(reference_id),
        Some("REF-1".into()),
        Some("note".into()),
        "2026-01-01T10:00:00".into(),
    );
    assert_eq!(movement.id(), id);
    assert_eq!(movement.warehouse_id(), warehouse_id);
    assert_eq!(movement.product_id(), product_id);
    assert_eq!(movement.movement_type(), MovementType::TransferIn);
    assert_eq!(movement.quantity(), dec("4"));
    assert_eq!(movement.previous_stock(), dec("1"));
    assert_eq!(movement.new_stock(), dec("5"));
    assert_eq!(movement.origin_movement_id(), Some(origin_id));
    assert_eq!(movement.transfer_batch_id(), Some("batch"));
    assert_eq!(movement.reference_type(), Some(ReferenceType::Transfer));
    assert_eq!(movement.reference_id(), Some(reference_id));
    assert_eq!(movement.reference_number(), Some("REF-1"));
    assert_eq!(movement.notes(), Some("note"));
    assert_eq!(movement.created_at(), "2026-01-01T10:00:00");
}
