use app::features::finance::treasury::payment_methods::application::mappers::payment_method_mapper::PaymentMethodMapper;
use app::features::finance::treasury::payment_methods::domain::entity::payment_method::PaymentMethod;

#[test]
fn maps_payment_method_to_response() {
    let method = PaymentMethod::reconstitute(
        uuid::Uuid::new_v4(),
        "PM-0001".into(),
        "Cash".into(),
        Some("Counter".into()),
        true,
        "2026-01-01T00:00:00".into(),
        "2026-01-01T00:00:00".into(),
    );
    let response = PaymentMethodMapper::to_response(&method, true);
    assert_eq!(response.code, "PM-0001");
    assert_eq!(response.name, "Cash");
    assert_eq!(response.description.as_deref(), Some("Counter"));
    assert!(response.is_active);
    assert!(response.has_associated_records);
    assert_eq!(response.id, method.id.value());
}
