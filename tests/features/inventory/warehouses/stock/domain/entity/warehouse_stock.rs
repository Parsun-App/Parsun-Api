use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::domain::entity::warehouse_stock::WarehouseStock;
use laravel::numeric::Decimal;
use uuid::Uuid;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

#[test]
fn create_starts_with_zero_quantities_and_untouched() {
    let warehouse_id = Uuid::new_v4();
    let product_id = Uuid::new_v4();
    let stock = WarehouseStock::create(warehouse_id, product_id);
    assert_eq!(stock.warehouse_id(), warehouse_id);
    assert_eq!(stock.product_id(), product_id);
    assert_eq!(stock.quantity(), dec("0"));
    assert_eq!(stock.reserved(), dec("0"));
    assert_eq!(stock.minimum_stock(), dec("0"));
    assert_eq!(stock.available_quantity(), dec("0"));
    assert!(!stock.touched());
}

#[test]
fn add_stock_requires_positive_amount_and_marks_touched() {
    let mut stock = WarehouseStock::create(Uuid::new_v4(), Uuid::new_v4());
    for amount in ["0", "-1"] {
        let error = stock.add_stock(dec(amount)).expect_err("non-positive");
        assert!(matches!(error, StockError::Validation(_)));
    }
    stock.add_stock(dec("5.5")).expect("add");
    assert_eq!(stock.quantity(), dec("5.5"));
    assert!(stock.touched());
}

#[test]
fn remove_stock_validates_positive_and_available_quantity() {
    let mut stock = WarehouseStock::create(Uuid::new_v4(), Uuid::new_v4());
    stock.add_stock(dec("10")).expect("add");
    let error = stock.remove_stock(dec("0")).expect_err("zero");
    assert!(matches!(error, StockError::Validation(_)));
    let error = stock.remove_stock(dec("11")).expect_err("insufficient");
    assert!(error.to_string().contains("Insufficient stock"));
    assert_eq!(stock.quantity(), dec("10"));
    stock.remove_stock(dec("4")).expect("remove");
    assert_eq!(stock.quantity(), dec("6"));
}

#[test]
fn adjust_stock_sets_non_negative_quantity() {
    let mut stock = WarehouseStock::create(Uuid::new_v4(), Uuid::new_v4());
    stock.adjust_stock(dec("8")).expect("adjust");
    assert_eq!(stock.quantity(), dec("8"));
    assert!(stock.touched());
    let error = stock.adjust_stock(dec("-0.01")).expect_err("negative");
    assert!(matches!(error, StockError::Validation(_)));
    assert_eq!(stock.quantity(), dec("8"));
}

#[test]
fn set_minimum_stock_validates_and_does_not_mark_touched() {
    let mut stock = WarehouseStock::create(Uuid::new_v4(), Uuid::new_v4());
    stock.add_stock(dec("3")).expect("add");
    assert!(stock.touched());
    stock.set_minimum_stock(dec("2")).expect("minimum");
    assert_eq!(stock.minimum_stock(), dec("2"));
    assert!(!stock.touched());
    let error = stock.set_minimum_stock(dec("-1")).expect_err("negative");
    assert!(matches!(error, StockError::Validation(_)));
    assert_eq!(stock.minimum_stock(), dec("2"));
}

#[test]
fn available_quantity_subtracts_reserved_and_reconstitute_preserves_fields() {
    let id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let product_id = Uuid::new_v4();
    let stock = WarehouseStock::reconstitute(
        id,
        warehouse_id,
        product_id,
        dec("10"),
        dec("3"),
        dec("1"),
        "2026-01-01".into(),
        "2026-01-02".into(),
    );
    assert_eq!(stock.id(), id);
    assert_eq!(stock.warehouse_id(), warehouse_id);
    assert_eq!(stock.product_id(), product_id);
    assert_eq!(stock.available_quantity(), dec("7"));
    assert_eq!(stock.minimum_stock(), dec("1"));
    assert_eq!(stock.last_movement_at(), "2026-01-01");
    assert_eq!(stock.updated_at(), "2026-01-02");
    assert!(!stock.touched());
}
