use app::features::inventory::warehouses::management::application::queries::use_case::list_warehouses_use_case::{
    ListWarehousesQuery, ListWarehousesUseCase,
};
use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use uuid::Uuid;

use crate::warehouses::management::domain::repository::warehouse_repository::FakeWarehouseRepository;

fn query() -> ListWarehousesQuery {
    ListWarehousesQuery {
        search: None,
        active: None,
        page: None,
        size: None,
        order_by: None,
        order_dir: None,
        action: None,
    }
}

fn warehouse(code: &str, name: &str) -> Warehouse {
    Warehouse::create(code, name, None, None, None, None).expect("warehouse")
}

#[tokio::test]
async fn lists_warehouses_with_defaults_and_search_normalization() {
    let repository = FakeWarehouseRepository::with(vec![warehouse("WH-A", "Alpha"), warehouse("WH-B", "Beta")]);
    let use_case = ListWarehousesUseCase::new(repository.clone());

    let mut list_query = query();
    list_query.search = Some("  Alpha  ".into());
    let response = use_case.execute(list_query).await.expect("list");
    assert_eq!(response.total_elements, 1);
    assert_eq!(response.content[0].name, "Alpha");
    assert_eq!(response.size, 20);

    let call = repository.calls()[0].clone();
    assert_eq!(call.search.as_deref(), Some("Alpha"));
    assert_eq!(call.page, 0);
    assert_eq!(call.size, 20);
    assert!(!call.delete_only);
    assert_eq!(call.order, "w.name ASC");
}

#[tokio::test]
async fn applies_delete_action_and_order_fragments() {
    let first = warehouse("WH-1", "First");
    let second = warehouse("WH-2", "Second");
    let first_id = first.id();
    let repository = FakeWarehouseRepository::with(vec![first, second]);
    repository.mark_associated(first_id);
    let use_case = ListWarehousesUseCase::new(repository.clone());

    let mut list_query = query();
    list_query.action = Some("DELETE".into());
    list_query.order_by = Some("code".into());
    list_query.order_dir = Some("desc".into());
    list_query.page = Some(0);
    list_query.size = Some(1);
    let response = use_case.execute(list_query).await.expect("delete list");
    assert_eq!(response.total_elements, 1);
    assert!(response.content[0].deletable);
    let call = repository.calls().last().expect("call").clone();
    assert!(call.delete_only);
    assert_eq!(call.order, "w.code DESC");
    assert_eq!(call.page, 0);
    assert_eq!(call.size, 1);

    let mut list_query = query();
    list_query.order_by = Some("state".into());
    list_query.order_dir = Some("asc".into());
    list_query.size = Some(5000);
    let response = use_case.execute(list_query).await.expect("state order");
    assert_eq!(response.size, 1000);
    assert_eq!(repository.calls().last().expect("call").order, "w.state ASC");

    let mut list_query = query();
    list_query.order_by = Some("createdAt".into());
    list_query.order_dir = Some("desc".into());
    list_query.size = Some(0);
    let response = use_case.execute(list_query).await.expect("created order");
    assert_eq!(response.size, 20);
    assert_eq!(repository.calls().last().expect("call").order, "w.created_at DESC");
}

#[tokio::test]
async fn maps_options_and_delegates_active_filter() {
    let id = Uuid::new_v4();
    let repository = FakeWarehouseRepository::new();
    repository.set_options(vec![(id, "Main".into())]);
    let use_case = ListWarehousesUseCase::new(repository.clone());

    let options = use_case.execute_options(Some(true)).await.expect("options");
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].id, id);
    assert_eq!(options[0].name, "Main");
    assert_eq!(repository.option_calls(), vec![Some(true)]);
}
