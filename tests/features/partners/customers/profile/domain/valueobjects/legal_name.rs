use app::features::partners::customers::profile::domain::entity::customer::CustomerError;
use app::features::partners::customers::profile::domain::valueobjects::legal_name::LegalName;

#[test]
fn trims_and_validates_length() {
    assert_eq!(LegalName::new("  Acme Corp  ").expect("name").value(), "Acme Corp");
    assert!(matches!(LegalName::new(" "), Err(CustomerError::Validation(_))));
    assert!(matches!(LegalName::new("a"), Err(CustomerError::Validation(_))));
    assert!(matches!(
        LegalName::new(&"x".repeat(201)),
        Err(CustomerError::Validation(_))
    ));
}
