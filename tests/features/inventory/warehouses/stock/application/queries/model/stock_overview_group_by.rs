use app::features::inventory::warehouses::stock::application::queries::model::stock_overview_group_by::StockOverviewGroupBy;

#[test]
fn parses_all_grouping_modes_and_rejects_unknown() {
    assert_eq!(StockOverviewGroupBy::parse("none"), Some(StockOverviewGroupBy::None));
    assert_eq!(
        StockOverviewGroupBy::parse("Product"),
        Some(StockOverviewGroupBy::Product)
    );
    assert_eq!(
        StockOverviewGroupBy::parse("WAREHOUSE"),
        Some(StockOverviewGroupBy::Warehouse)
    );
    assert_eq!(StockOverviewGroupBy::parse("MOVEMENT_TYPE"), None);
    assert_eq!(StockOverviewGroupBy::parse(""), None);
}
