use app::features::partners::customers::profile::domain::valueobjects::address_id::AddressId;

#[test]
fn generates_unique_ids() {
    let first = AddressId::generate();
    let second = AddressId::generate();
    assert_ne!(first.value(), second.value());
}
