use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::application::movements::model::stock_movement_filter::StockMovementFilter;
use app::features::inventory::warehouses::stock::application::movements::model::stock_movement_group_by::StockMovementGroupBy;

#[test]
fn builds_filter_and_trims_search() {
    let filter = StockMovementFilter::new(
        vec![],
        vec![],
        vec![],
        vec![],
        Some("  entry  ".into()),
        0,
        20,
        StockMovementGroupBy::None,
    )
    .expect("filter");
    assert_eq!(filter.search, "entry");
    assert_eq!(filter.size, 20);
}

#[test]
fn rejects_invalid_pagination_and_search_length() {
    let error =
        StockMovementFilter::new(vec![], vec![], vec![], vec![], None, -1, 20, StockMovementGroupBy::None)
            .expect_err("negative page");
    assert!(matches!(error, StockError::Validation(_)));
    for size in [0, 201] {
        let error =
            StockMovementFilter::new(vec![], vec![], vec![], vec![], None, 0, size, StockMovementGroupBy::None)
                .expect_err("size");
        assert!(matches!(error, StockError::Validation(_)));
    }
    let long = "x".repeat(201);
    let error = StockMovementFilter::new(
        vec![],
        vec![],
        vec![],
        vec![],
        Some(long),
        0,
        20,
        StockMovementGroupBy::None,
    )
    .expect_err("long search");
    assert!(matches!(error, StockError::Validation(_)));
}
