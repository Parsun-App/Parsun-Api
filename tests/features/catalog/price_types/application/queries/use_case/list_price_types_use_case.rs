use app::features::catalog::price_types::application::queries::use_case::{ListPriceTypesQuery, ListPriceTypesUseCase};
use app::features::catalog::price_types::domain::entity::PriceType;

use crate::support::fakes::FakePriceTypeRepository;

fn query() -> ListPriceTypesQuery {
    ListPriceTypesQuery {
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
async fn lists_price_types_with_default_pagination() {
    let repository = FakePriceTypeRepository::with(vec![
        PriceType::create("Retail", None).expect("price type"),
        PriceType::create("Wholesale", None).expect("price type"),
    ]);
    let use_case = ListPriceTypesUseCase::new(repository.clone());

    let page = use_case.execute(query()).await.expect("listed");

    assert_eq!(page.content.len(), 2);
    assert_eq!(page.total_elements, 2);
    assert_eq!(page.size, 10);
    assert!(page.first);
    assert!(page.last);
}

#[tokio::test]
async fn forwards_filters_and_delete_only_action() {
    let repository = FakePriceTypeRepository::with(vec![
        PriceType::create("Retail", None).expect("price type"),
        PriceType::create("Wholesale", None).expect("price type"),
    ]);
    let use_case = ListPriceTypesUseCase::new(repository.clone());

    let mut request = query();
    request.search = Some("  retail ".to_owned());
    request.active = Some(true);
    request.size = Some(5);
    request.order_by = Some("createdAt".to_owned());
    request.order_dir = Some("desc".to_owned());
    request.action = Some("DELETE".to_owned());

    let page = use_case.execute(request).await.expect("listed");

    assert_eq!(page.total_elements, 1);
    assert_eq!(page.content[0].name, "Retail");
    let call = repository.last_call().expect("call recorded");
    assert_eq!(call.search.as_deref(), Some("retail"));
    assert!(call.delete_only);
    assert_eq!(call.size, 5);
    assert_eq!(call.order, "pt.created_at DESC");
}

#[tokio::test]
async fn clamps_invalid_page_size_to_default() {
    let repository = FakePriceTypeRepository::new();
    let use_case = ListPriceTypesUseCase::new(repository.clone());

    let mut request = query();
    request.size = Some(0);
    let page = use_case.execute(request).await.expect("listed");
    assert_eq!(page.size, 10);
    assert!(page.empty);
}
