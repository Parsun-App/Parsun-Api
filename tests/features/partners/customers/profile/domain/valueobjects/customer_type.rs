use app::features::partners::customers::profile::domain::entity::customer::CustomerError;
use app::features::partners::customers::profile::domain::valueobjects::customer_type::CustomerType;

#[test]
fn parses_and_formats_each_variant() {
    for raw in ["INDIVIDUAL", "BUSINESS", "GOVERNMENT", "NON_PROFIT"] {
        let parsed = CustomerType::parse(raw).expect("type");
        assert_eq!(parsed.as_str(), raw);
    }
    assert!(matches!(
        CustomerType::parse("OTHER"),
        Err(CustomerError::Validation(_))
    ));
}
