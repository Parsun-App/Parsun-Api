use app::features::catalog::categories::application::queries::use_case::{ListCategoriesQuery, ListCategoriesUseCase};
use app::features::catalog::categories::domain::entity::Category;

use crate::support::fakes::FakeCategoryRepository;

fn query() -> ListCategoriesQuery {
    ListCategoriesQuery {
        search: None,
        active: None,
        page: None,
        size: None,
        order_by: None,
        order_dir: None,
        action: None,
    }
}

#[tokio::test]
async fn lists_categories_with_default_pagination() {
    let repository = FakeCategoryRepository::with(vec![
        Category::create("Alimentos", None).expect("category"),
        Category::create("Bebidas", None).expect("category"),
        Category::create("Limpieza", None).expect("category"),
    ]);
    let use_case = ListCategoriesUseCase::new(repository.clone());

    let page = use_case.execute(query()).await.expect("listed");

    assert_eq!(page.content.len(), 3);
    assert_eq!(page.total_elements, 3);
    assert_eq!(page.size, 10);
    assert_eq!(page.number, 0);
    assert!(page.first);
    assert!(page.last);
    assert!(!page.empty);
}

#[tokio::test]
async fn forwards_filters_and_delete_only_action() {
    let repository = FakeCategoryRepository::with(vec![
        Category::create("Alimentos", None).expect("category"),
        Category::create("Bebidas", None).expect("category"),
    ]);
    let use_case = ListCategoriesUseCase::new(repository.clone());

    let mut request = query();
    request.search = Some("  ali ".to_owned());
    request.active = Some(true);
    request.page = Some(0);
    request.size = Some(5);
    request.order_by = Some("createdAt".to_owned());
    request.order_dir = Some("desc".to_owned());
    request.action = Some("DELETE".to_owned());

    let page = use_case.execute(request).await.expect("listed");

    assert_eq!(page.total_elements, 1);
    assert_eq!(page.content[0].name, "Alimentos");
    let call = repository.last_call().expect("call recorded");
    assert_eq!(call.search.as_deref(), Some("ali"));
    assert_eq!(call.active, Some(true));
    assert!(call.delete_only);
    assert_eq!(call.size, 5);
    assert_eq!(call.order, "c.created_at DESC");
}

#[tokio::test]
async fn clamps_invalid_page_size_to_default() {
    let repository = FakeCategoryRepository::new();
    let use_case = ListCategoriesUseCase::new(repository.clone());

    let mut request = query();
    request.size = Some(0);
    let page = use_case.execute(request).await.expect("listed");
    assert_eq!(page.size, 10);
    assert!(page.empty);

    let mut huge = query();
    huge.size = Some(5000);
    let page = use_case.execute(huge).await.expect("listed");
    assert_eq!(page.size, 1000);
}
