use app::features::catalog::price_types::application::mappers::PriceTypeMapper;
use app::features::catalog::price_types::domain::entity::PriceType;
use uuid::Uuid;

#[test]
fn maps_price_type_response() {
    let price_type = PriceType::reconstitute(
        Uuid::new_v4(),
        "Retail".to_owned(),
        Some("Storefront".to_owned()),
        true,
        "2026-01-01T08:00:00".to_owned(),
        "2026-01-02T09:00:00".to_owned(),
    );

    let response = PriceTypeMapper::to_response(&price_type, false);

    assert_eq!(response.id, price_type.id());
    assert_eq!(response.name, "Retail");
    assert_eq!(response.description.as_deref(), Some("Storefront"));
    assert!(response.active);
    assert!(!response.deletable);
    assert_eq!(response.created_at, "2026-01-01T08:00:00");
}
