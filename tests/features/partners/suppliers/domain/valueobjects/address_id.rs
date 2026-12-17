use app::features::partners::suppliers::domain::valueobjects::address_id::AddressId;

#[test]
fn generates_unique_ids() {
    assert_ne!(AddressId::generate().value(), AddressId::generate().value());
}
