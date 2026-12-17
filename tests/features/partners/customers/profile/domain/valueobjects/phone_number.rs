use app::features::partners::customers::profile::domain::entity::customer::CustomerError;
use app::features::partners::customers::profile::domain::valueobjects::phone_number::PhoneNumber;

#[test]
fn trims_and_rejects_blank_phone() {
    assert_eq!(
        PhoneNumber::new("  +58 212 0000 ").expect("phone").value(),
        "+58 212 0000"
    );
    assert!(matches!(PhoneNumber::new("   "), Err(CustomerError::Validation(_))));
}
