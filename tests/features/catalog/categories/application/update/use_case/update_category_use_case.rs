use app::features::catalog::categories::application::exceptions::CategoryError;
use app::features::catalog::categories::application::update::request::UpdateCategoryRequest;
use app::features::catalog::categories::application::update::use_case::UpdateCategoryUseCase;
use app::features::catalog::categories::domain::entity::Category;

use crate::support::fakes::FakeCategoryRepository;

#[tokio::test]
async fn updates_existing_category() {
    let category = Category::create("Original", Some("Old")).expect("category");
    let id = category.id();
    let repository = FakeCategoryRepository::with(vec![category]);
    let use_case = UpdateCategoryUseCase::new(repository);

    let response = use_case
        .execute(
            id,
            UpdateCategoryRequest {
                name: Some("Updated".to_owned()),
                description: Some("New".to_owned()),
                active: Some(false),
            },
        )
        .await
        .expect("updated");

    assert_eq!(response.id, id);
    assert_eq!(response.name, "Updated");
    assert_eq!(response.description.as_deref(), Some("New"));
    assert!(!response.active);
}

#[tokio::test]
async fn returns_not_found_for_missing_category() {
    let use_case = UpdateCategoryUseCase::new(FakeCategoryRepository::new());
    let id = uuid::Uuid::new_v4();

    let error = use_case
        .execute(
            id,
            UpdateCategoryRequest {
                name: Some("Name".to_owned()),
                description: None,
                active: None,
            },
        )
        .await
        .expect_err("missing");

    assert_eq!(error, CategoryError::NotFound(id));
}

#[tokio::test]
async fn rejects_duplicate_name_on_update() {
    let target = Category::create("Target", None).expect("category");
    let other = Category::create("Taken", None).expect("category");
    let id = target.id();
    let repository = FakeCategoryRepository::with(vec![target, other]);
    let use_case = UpdateCategoryUseCase::new(repository);

    let error = use_case
        .execute(
            id,
            UpdateCategoryRequest {
                name: Some("Taken".to_owned()),
                description: None,
                active: None,
            },
        )
        .await
        .expect_err("duplicate");

    assert_eq!(error, CategoryError::DuplicateName("Taken".to_owned()));
}
