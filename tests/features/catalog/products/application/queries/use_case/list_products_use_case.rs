use app::features::catalog::products::application::dto::request::{ListLowStockQuery, ListProductsQuery};
use app::features::catalog::products::application::queries::use_case::ListProductsUseCase;
use app::features::catalog::products::domain::entity::product::Product;
use uuid::Uuid;

use crate::products::domain::repository::product_repository::FakeProductRepository;

fn product(code: &str, name: &str, category_id: Uuid) -> Product {
    Product::create(
        Some(code),
        Some(name),
        None,
        Some(category_id),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("product")
}

fn list_query() -> ListProductsQuery {
    ListProductsQuery {
        customer_id: None,
        customer_ids: None,
        search: None,
        category_id: None,
        active: None,
        composite: None,
        low_stock: None,
        with_stock: None,
        page: None,
        size: None,
        order_by: None,
        order_dir: None,
        action: None,
    }
}

#[tokio::test]
async fn lists_products_with_flags_and_normalized_pagination() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    repository.add_category(category_id, "Alimentos");
    let p1 = product("A-1", "Alpha", category_id);
    let p2 = product("A-2", "Beta", category_id);
    let p1_id = p1.id();
    repository.add_product(p1);
    repository.add_product(p2);
    repository.mark_reference(p1_id);
    repository.mark_low_stock(p1_id);
    let use_case = ListProductsUseCase::new(repository.clone());

    let mut query = list_query();
    query.search = Some("  Alpha  ".into());
    query.size = Some(0);
    let response = use_case.execute(query).await.expect("list");
    assert_eq!(response.total_elements, 1);
    assert_eq!(response.content[0].name, "Alpha");
    assert!(!response.content[0].deletable);
    assert!(response.content[0].low_stock);
    assert_eq!(response.size, 10);
    let call = &repository.list_calls()[0];
    assert_eq!(call.search.as_deref(), Some("Alpha"));
    assert_eq!(call.size, 10);
    assert_eq!(call.order_by, "name");
    assert_eq!(call.order_dir, "asc");
}

#[tokio::test]
async fn applies_filters_and_low_stock() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    repository.add_category(category_id, "Alimentos");
    let low = product("LOW", "Low", category_id);
    let normal = product("OK", "Normal", category_id);
    let low_id = low.id();
    repository.add_product(low);
    repository.add_product(normal);
    repository.mark_low_stock(low_id);
    let use_case = ListProductsUseCase::new(repository.clone());

    let mut query = list_query();
    query.low_stock = Some(true);
    query.category_id = Some(category_id);
    query.size = Some(100);
    let response = use_case.execute(query).await.expect("low stock");
    assert_eq!(response.total_elements, 1);
    assert_eq!(response.content[0].name, "Low");
    assert_eq!(response.size, 100);

    let mut query = list_query();
    query.low_stock = Some(false);
    let response = use_case.execute(query).await.expect("not low stock");
    assert_eq!(response.total_elements, 1);
    assert_eq!(response.content[0].name, "Normal");

    let low_query = ListLowStockQuery {
        search: None,
        category_id: Some(category_id),
        active: None,
        composite: None,
        page: None,
        size: Some(5),
        order_by: Some("code".into()),
        order_dir: Some("desc".into()),
    };
    let response = use_case.execute_low_stock(low_query).await.expect("low");
    assert_eq!(response.total_elements, 1);
    let call = repository.list_calls().last().expect("call").clone();
    assert_eq!(call.size, 5);
    assert_eq!(call.order_by, "code");
    assert_eq!(call.order_dir, "desc");
    assert!(call.low_stock_ids.is_some());
}

#[tokio::test]
async fn action_delete_filters_deletable_products() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    repository.add_category(category_id, "Alimentos");
    let deletable = product("DEL", "Deletable", category_id);
    let referenced = product("REF", "Referenced", category_id);
    let referenced_id = referenced.id();
    repository.add_product(deletable);
    repository.add_product(referenced);
    repository.mark_reference(referenced_id);
    let use_case = ListProductsUseCase::new(repository.clone());

    let mut query = list_query();
    query.action = Some("DELETE".into());
    query.size = Some(1);
    let response = use_case.execute(query).await.expect("delete action");
    assert_eq!(response.total_elements, 1);
    assert_eq!(response.content.len(), 1);
    assert!(response.content[0].deletable);
}

#[tokio::test]
async fn caps_size_at_one_thousand() {
    let repository = FakeProductRepository::new();
    let use_case = ListProductsUseCase::new(repository.clone());
    let mut query = list_query();
    query.size = Some(5000);
    let response = use_case.execute(query).await.expect("list");
    assert_eq!(response.size, 1000);
    assert_eq!(repository.list_calls()[0].size, 1000);
}
