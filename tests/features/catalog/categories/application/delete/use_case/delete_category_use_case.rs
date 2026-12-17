use app::features::catalog::categories::application::delete::use_case::DeleteCategoryUseCase;
use app::features::catalog::categories::application::exceptions::CategoryError;
use app::features::catalog::categories::domain::entity::Category;

use crate::support::fakes::FakeCategoryRepository;

#[tokio::test]
async fn deactivates_category_without_active_products() {
    let category = Category::create("Supplies", None).expect("category");
    let id = category.id();
    let repository = FakeCategoryRepository::with(vec![category]);
    let use_case = DeleteCategoryUseCase::new(repository.clone());

    use_case.execute(id).await.expect("deactivated");

    let stored = repository.stored();
    let updated = stored.iter().find(|stored| stored.id() == id).expect("stored");
    assert!(!updated.active());
}

#[tokio::test]
async fn rejects_category_with_active_products() {
    let category = Category::create("Supplies", None).expect("category");
    let id = category.id();
    let repository = FakeCategoryRepository::with(vec![category]).with_active_products(3);
    let use_case = DeleteCategoryUseCase::new(repository.clone());

    let error = use_case.execute(id).await.expect_err("in use");

    assert_eq!(error, CategoryError::HasActiveProducts(id));
}

#[tokio::test]
async fn returns_not_found_for_missing_category() {
    let use_case = DeleteCategoryUseCase::new(FakeCategoryRepository::new());
    let id = uuid::Uuid::new_v4();

    let error = use_case.execute(id).await.expect_err("missing");

    assert_eq!(error, CategoryError::NotFound(id));
}
