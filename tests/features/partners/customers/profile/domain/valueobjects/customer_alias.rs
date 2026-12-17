use app::features::partners::customers::profile::domain::entity::customer::CustomerError;
use app::features::partners::customers::profile::domain::valueobjects::customer_alias::CustomerAlias;

#[test]
fn trims_and_validates_length() {
    assert_eq!(CustomerAlias::new("  Acme  ").expect("alias").value(), "Acme");
    for raw in ["", "   ", "x"] {
        assert!(matches!(CustomerAlias::new(raw), Err(CustomerError::Validation(_))));
    }
    assert!(matches!(
        CustomerAlias::new(&"x".repeat(101)),
        Err(CustomerError::Validation(_))
    ));
}
