use app::features::catalog::categories::application::create::request::CreateCategoryRequest;
use app::features::catalog::categories::application::create::use_case::CreateCategoryUseCase;
use app::features::catalog::categories::application::exceptions::CategoryError;
use app::features::catalog::categories::domain::entity::Category;

use crate::support::fakes::FakeCategoryRepository;

#[tokio::test]
async fn creates_category_when_name_is_available() {
    let repository = FakeCategoryRepository::new();
    let use_case = CreateCategoryUseCase::new(repository);

    let response = use_case
        .execute(CreateCategoryRequest {
            name: Some("  Supplies  ".to_owned()),
            description: Some("Office supplies".to_owned()),
        })
        .await
        .expect("created");

    assert_eq!(response.name, "Supplies");
    assert_eq!(response.description.as_deref(), Some("Office supplies"));
    assert!(response.active);
    assert_eq!(response.product_count, 0);
}

#[tokio::test]
async fn rejects_duplicate_category_name() {
    let existing = Category::create("Supplies", None).expect("category");
    let use_case = CreateCategoryUseCase::new(FakeCategoryRepository::with(vec![existing]));

    let error = use_case
        .execute(CreateCategoryRequest {
            name: Some("supplies".to_owned()),
            description: None,
        })
        .await
        .expect_err("duplicate");

    assert!(matches!(error, CategoryError::DuplicateName(name) if name == "supplies"));
}

#[tokio::test]
async fn rejects_blank_category_name_before_saving() {
    let repository = FakeCategoryRepository::new();
    let use_case = CreateCategoryUseCase::new(repository);

    let error = use_case
        .execute(CreateCategoryRequest {
            name: Some("   ".to_owned()),
            description: None,
        })
        .await
        .expect_err("blank");

    assert!(matches!(error, CategoryError::Validation(_)));
}
