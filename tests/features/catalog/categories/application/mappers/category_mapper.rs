use app::features::catalog::categories::application::mappers::CategoryMapper;
use app::features::catalog::categories::domain::entity::Category;
use uuid::Uuid;

fn category() -> Category {
    Category::reconstitute(
        Uuid::new_v4(),
        "Alimentos".to_owned(),
        Some("Comestibles".to_owned()),
        true,
        "2026-01-01T08:00:00".to_owned(),
        "2026-01-02T09:00:00".to_owned(),
    )
}

#[test]
fn maps_detail_response() {
    let category = category();
    let response = CategoryMapper::to_detail_response(&category, 7);

    assert_eq!(response.id, category.id());
    assert_eq!(response.name, "Alimentos");
    assert_eq!(response.description.as_deref(), Some("Comestibles"));
    assert!(response.active);
    assert_eq!(response.product_count, 7);
    assert_eq!(response.created_at, "2026-01-01T08:00:00");
    assert_eq!(response.updated_at, "2026-01-02T09:00:00");
}

#[test]
fn maps_list_response_with_deletable_flag() {
    let category = category();
    let response = CategoryMapper::to_list_response(&category, false);

    assert_eq!(response.id, category.id());
    assert_eq!(response.name, "Alimentos");
    assert!(!response.deletable);
}
