use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::application::queries::model::stock_overview_filter::StockOverviewFilter;
use app::features::inventory::warehouses::stock::application::queries::model::stock_overview_group_by::StockOverviewGroupBy;
use uuid::Uuid;

#[test]
fn builds_filter_with_defaults_and_trims_search() {
    let filter = StockOverviewFilter::new(None, None, Some("  rice  ".into()), 0, 10, StockOverviewGroupBy::None)
        .expect("filter");
    assert_eq!(filter.search, "rice");
    assert_eq!(filter.page, 0);
    assert_eq!(filter.size, 10);
    assert_eq!(filter.group_by, StockOverviewGroupBy::None);
}

#[test]
fn rejects_invalid_pagination_and_long_search() {
    let error =
        StockOverviewFilter::new(None, None, None, -1, 10, StockOverviewGroupBy::None).expect_err("negative page");
    assert!(matches!(error, StockError::Validation(_)));
    for size in [0, 101] {
        let error = StockOverviewFilter::new(None, None, None, 0, size, StockOverviewGroupBy::None)
            .expect_err("size out of range");
        assert!(matches!(error, StockError::Validation(_)));
    }
    let long = "x".repeat(201);
    let error =
        StockOverviewFilter::new(None, None, Some(long), 0, 10, StockOverviewGroupBy::None).expect_err("long search");
    assert!(matches!(error, StockError::Validation(_)));
}

#[test]
fn parses_group_by_values() {
    assert_eq!(StockOverviewGroupBy::parse("NONE"), Some(StockOverviewGroupBy::None));
    assert_eq!(
        StockOverviewGroupBy::parse(" product "),
        Some(StockOverviewGroupBy::Product)
    );
    assert_eq!(
        StockOverviewGroupBy::parse("WAREHOUSE"),
        Some(StockOverviewGroupBy::Warehouse)
    );
    assert_eq!(StockOverviewGroupBy::parse("other"), None);
    let _ = Uuid::new_v4();
}
