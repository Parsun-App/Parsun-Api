use app::features::partners::suppliers::domain::entity::supplier::SupplierError;
use app::features::partners::suppliers::domain::valueobjects::supplier_type::SupplierType;

#[test]
fn parses_and_formats_types() {
    for raw in ["NATURAL", "JURIDICO"] {
        assert_eq!(SupplierType::parse(raw).expect("type").as_str(), raw);
    }
    assert!(matches!(
        SupplierType::parse("OTHER"),
        Err(SupplierError::Validation(_))
    ));
}
