use app::features::analytics::dashboard::domain::entity::dashboard_snapshot::DashboardPeriod;

#[test]
fn normalizes_supported_periods_case_insensitively() {
    assert_eq!(DashboardPeriod::normalized(Some(" day ")).value, "DAY");
    assert_eq!(DashboardPeriod::normalized(Some("week")).value, "WEEK");
    assert_eq!(DashboardPeriod::normalized(Some("MONTH")).value, "MONTH");
    assert_eq!(DashboardPeriod::normalized(Some("Year")).value, "YEAR");
}

#[test]
fn falls_back_to_month_for_missing_or_invalid_periods() {
    assert_eq!(DashboardPeriod::normalized(None).value, "MONTH");
    assert_eq!(DashboardPeriod::normalized(Some("quarter")).value, "MONTH");
    assert_eq!(DashboardPeriod::normalized(Some("")).value, "MONTH");
}
