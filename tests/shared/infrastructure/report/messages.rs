use app::shared::infrastructure::report::messages;
use laravel::testing::prelude::*;

#[test]
fn reads_spanish_message_and_falls_back_to_key() {
    assert_eq!(
        messages::text("catalog.products.reports.commercialCatalog"),
        "Catálogo Comercial"
    );
    assert_eq!(messages::text("missing.translation.key"), "missing.translation.key");
}

#[test]
fn maps_status_codes_to_spanish_labels() {
    assert_eq!(messages::code("DRAFT"), "Borrador");
    assert_eq!(messages::code("  partially_paid "), "Pagado parcialmente");
    assert_eq!(messages::code("UNKNOWN_CODE"), "UNKNOWN_CODE");
    assert_eq!(messages::code("   "), "");
}

#[test]
fn formats_dates_and_datetimes_for_documents() {
    assert_eq!(messages::date_dd_mm_yyyy("2026-12-16"), "16/12/2026");
    assert_eq!(messages::datetime_dd_mm_yyyy("2026-12-16T14:30:45"), "16/12/2026 14:30");
}

#[laravel::test]
async fn formats_today_with_application_clock(_app: Application) {
    assert_eq!(messages::today_dd_mm_yyyy().len(), 10);
}

#[test]
fn formats_spanish_decimals_and_money() {
    assert_eq!(messages::decimal_es(1234.5, 2), "1.234,50");
    assert_eq!(messages::decimal_es(-1234.567, 2), "-1.234,57");
    assert_eq!(messages::decimal_es(1234.5, 0), "1.234");
    assert_eq!(messages::decimal_es_str("1234.5", 2), "1.234,50");
    assert_eq!(messages::money("1234.5"), "$1.234,50");
    assert_eq!(messages::number("1234.5"), "1.234,50");
}

#[test]
fn formats_count_patterns_and_quantities() {
    assert_eq!(messages::format_counts("Total: %d de %d", &[3, 10]), "Total: 3 de 10");
    assert_eq!(messages::quantity(5.0, "UNIT"), "5 (u)");
    assert_eq!(messages::quantity(2.5, "KG"), "2,5 (kg)");
    assert_eq!(messages::quantity(12.0, "KG"), "12 (kg)");
    assert_eq!(messages::quantity(3.25, "UNKNOWN"), "3,25");
    assert_eq!(messages::quantity(3.0, "UNKNOWN"), "3");
}
