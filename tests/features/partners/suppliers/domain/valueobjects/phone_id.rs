use app::features::partners::suppliers::domain::valueobjects::phone_id::PhoneId;

#[test]
fn generates_unique_ids() {
    assert_ne!(PhoneId::generate().value(), PhoneId::generate().value());
}
