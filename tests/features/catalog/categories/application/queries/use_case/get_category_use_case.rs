use app::features::catalog::categories::application::exceptions::CategoryError;
use app::features::catalog::categories::application::queries::use_case::GetCategoryUseCase;
use app::features::catalog::categories::domain::entity::Category;

use crate::support::fakes::FakeCategoryRepository;

#[tokio::test]
async fn returns_category_detail_with_product_count() {
    let category = Category::create("Supplies", Some("Desc")).expect("category");
    let id = category.id();
    let repository = FakeCategoryRepository::with(vec![category]).with_active_products(4);
    let use_case = GetCategoryUseCase::new(repository);

    let response = use_case.execute(id).await.expect("found");

    assert_eq!(response.id, id);
    assert_eq!(response.name, "Supplies");
    assert_eq!(response.product_count, 4);
}

#[tokio::test]
async fn returns_not_found_for_missing_category() {
    let use_case = GetCategoryUseCase::new(FakeCategoryRepository::new());
    let id = uuid::Uuid::new_v4();

    let error = use_case.execute(id).await.expect_err("missing");

    assert_eq!(error, CategoryError::NotFound(id));
}
