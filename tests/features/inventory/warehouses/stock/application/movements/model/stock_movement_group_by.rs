use app::features::inventory::warehouses::stock::application::movements::model::stock_movement_group_by::StockMovementGroupBy;

#[test]
fn parses_all_movement_grouping_modes() {
    assert_eq!(StockMovementGroupBy::parse("none"), Some(StockMovementGroupBy::None));
    assert_eq!(
        StockMovementGroupBy::parse("PRODUCT"),
        Some(StockMovementGroupBy::Product)
    );
    assert_eq!(
        StockMovementGroupBy::parse(" warehouse "),
        Some(StockMovementGroupBy::Warehouse)
    );
    assert_eq!(
        StockMovementGroupBy::parse("movement_type"),
        Some(StockMovementGroupBy::MovementType)
    );
    assert_eq!(StockMovementGroupBy::parse("unknown"), None);
}
