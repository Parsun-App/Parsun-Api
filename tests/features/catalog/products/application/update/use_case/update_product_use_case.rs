use app::features::catalog::products::application::dto::request::ProductPriceRequest;
use app::features::catalog::products::application::update::request::{ComponentRequest, UpdateProductRequest};
use app::features::catalog::products::application::update::use_case::UpdateProductUseCase;
use app::features::catalog::products::domain::entity::product::Product;
use app::features::catalog::products::domain::exceptions::ProductError;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::products::domain::repository::product_repository::FakeProductRepository;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

fn product(category_id: Uuid, code: &str) -> Product {
    Product::create(
        Some(code),
        Some("Original"),
        Some("Desc"),
        Some(category_id),
        false,
        None,
        false,
        None,
        None,
        Some(dec("5")),
    )
    .expect("product")
}

fn request(category_id: Uuid) -> UpdateProductRequest {
    UpdateProductRequest {
        name: Some("Updated".into()),
        description: Some("New".into()),
        category_id: Some(category_id),
        purchase_price: Some(dec("8")),
        composite: None,
        components: None,
        product_prices: None,
        active: Some(true),
        sell_by_lot: None,
        lot_type: None,
        units_per_lot: None,
    }
}

#[tokio::test]
async fn updates_simple_product_fields() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    repository.add_category(category_id, "Bebidas");
    let existing = product(category_id, "SKU-1");
    let id = existing.id();
    repository.add_product(existing);
    let use_case = UpdateProductUseCase::new(repository.clone());

    let mut req = request(category_id);
    req.active = Some(false);
    let response = use_case.execute(id, req).await.expect("updated");

    assert_eq!(response.name, "Updated");
    assert_eq!(response.description.as_deref(), Some("New"));
    assert_eq!(response.category_name, "Bebidas");
    assert_eq!(response.purchase_price, Some(dec("8")));
    assert!(!response.active);
    assert_eq!(repository.stored()[0].name(), "Updated");
}

#[tokio::test]
async fn returns_not_found_for_missing_product() {
    let repository = FakeProductRepository::new();
    repository.add_category(Uuid::nil(), "Alimentos");
    let use_case = UpdateProductUseCase::new(repository);
    let error = use_case
        .execute(Uuid::new_v4(), request(Uuid::nil()))
        .await
        .expect_err("missing");
    assert!(matches!(error, ProductError::NotFound(_)));
}

#[tokio::test]
async fn requires_existing_category_and_valid_name() {
    let repository = FakeProductRepository::new();
    repository.add_category(Uuid::nil(), "Alimentos");
    let existing = product(Uuid::nil(), "SKU-2");
    let id = existing.id();
    repository.add_product(existing);
    let use_case = UpdateProductUseCase::new(repository);

    let error = use_case
        .execute(id, request(Uuid::new_v4()))
        .await
        .expect_err("category missing");
    assert!(matches!(error, ProductError::CategoryNotFound(_)));

    let mut req = request(Uuid::nil());
    req.name = Some("   ".into());
    let error = use_case.execute(id, req).await.expect_err("blank name");
    assert!(matches!(error, ProductError::Validation(_)));
}

#[tokio::test]
async fn updates_lot_configuration_and_rejects_when_disabled() {
    let repository = FakeProductRepository::new();
    repository.add_category(Uuid::nil(), "Alimentos");
    let existing = product(Uuid::nil(), "SKU-3");
    let id = existing.id();
    repository.add_product(existing);
    let use_case = UpdateProductUseCase::new(repository.clone());

    let mut req = request(Uuid::nil());
    req.sell_by_lot = Some(true);
    req.lot_type = Some("BOX".into());
    req.units_per_lot = Some(6);
    let response = use_case.execute(id, req).await.expect("lots enabled");
    assert!(response.sell_by_lot);
    assert_eq!(response.lot_type.as_deref(), Some("BOX"));
    assert_eq!(response.units_per_lot, Some(6));

    repository.set_sell_by_lot_enabled(false);
    let mut req = request(Uuid::nil());
    req.sell_by_lot = Some(true);
    req.lot_type = Some("BOX".into());
    req.units_per_lot = Some(6);
    let error = use_case.execute(id, req).await.expect_err("lot disabled");
    assert!(matches!(error, ProductError::Validation(_)));
}

#[tokio::test]
async fn upgrades_to_composite_and_replaces_components() {
    let repository = FakeProductRepository::new();
    repository.add_category(Uuid::nil(), "Alimentos");
    let component = product(Uuid::nil(), "COMP-1");
    repository.add_product(component.clone());
    let existing = product(Uuid::nil(), "KIT-1");
    let id = existing.id();
    repository.add_product(existing);
    let use_case = UpdateProductUseCase::new(repository.clone());

    let mut req = request(Uuid::nil());
    req.composite = Some(true);
    req.components = Some(vec![ComponentRequest {
        component_product_id: Some(component.id()),
        quantity: Some(dec("3")),
    }]);
    let response = use_case.execute(id, req).await.expect("composite updated");
    assert!(response.composite);
    assert_eq!(response.components.len(), 1);
    assert_eq!(response.components[0].component_product_code, "COMP-1");
    assert_eq!(response.components[0].quantity, dec("3"));
}

#[tokio::test]
async fn rejects_invalid_component_updates() {
    let repository = FakeProductRepository::new();
    repository.add_category(Uuid::nil(), "Alimentos");
    let composite = Product::create(
        Some("COMPOSITE"),
        Some("Composite"),
        None,
        Some(Uuid::nil()),
        true,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("composite");
    repository.add_product(composite.clone());
    let existing = product(Uuid::nil(), "KIT-2");
    let id = existing.id();
    repository.add_product(existing);
    let use_case = UpdateProductUseCase::new(repository.clone());

    let mut req = request(Uuid::nil());
    req.components = Some(vec![ComponentRequest {
        component_product_id: Some(composite.id()),
        quantity: Some(dec("1")),
    }]);
    // Existing is not composite yet, so components are ignored.
    let response = use_case.execute(id, req).await.expect("non-composite ignores");
    assert!(response.components.is_empty());

    let mut req = request(Uuid::nil());
    req.composite = Some(true);
    req.components = Some(vec![ComponentRequest {
        component_product_id: Some(composite.id()),
        quantity: Some(dec("1")),
    }]);
    let error = use_case.execute(id, req).await.expect_err("composite component");
    assert!(matches!(error, ProductError::CompositeCannotBeComponent(_)));

    let simple = Product::create(
        Some("SIMPLE-UPD"),
        Some("Simple"),
        None,
        Some(Uuid::nil()),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("simple");
    repository.add_product(simple.clone());
    let mut req = request(Uuid::nil());
    req.composite = Some(true);
    req.components = Some(vec![
        ComponentRequest {
            component_product_id: Some(simple.id()),
            quantity: Some(dec("1")),
        },
        ComponentRequest {
            component_product_id: Some(simple.id()),
            quantity: Some(dec("1")),
        },
    ]);
    let error = use_case.execute(id, req).await.expect_err("duplicate component");
    assert!(matches!(error, ProductError::DuplicateComponent(_)));
}

#[tokio::test]
async fn replaces_product_prices() {
    let repository = FakeProductRepository::new();
    repository.add_category(Uuid::nil(), "Alimentos");
    let price_type_id = Uuid::new_v4();
    repository.add_price_type(price_type_id, "Detal");
    let existing = product(Uuid::nil(), "SKU-4");
    let id = existing.id();
    repository.add_product(existing);
    let use_case = UpdateProductUseCase::new(repository.clone());

    let mut req = request(Uuid::nil());
    req.product_prices = Some(vec![ProductPriceRequest {
        price_type_id: Some(price_type_id),
        price: Some(dec("12")),
        profit_margin: Some(dec("10")),
    }]);
    let response = use_case.execute(id, req).await.expect("prices updated");
    assert_eq!(response.product_prices.len(), 1);
    assert_eq!(response.product_prices[0].price_type_name, "Detal");
    assert_eq!(response.product_prices[0].price, dec("12"));

    let mut req = request(Uuid::nil());
    req.product_prices = Some(vec![ProductPriceRequest {
        price_type_id: Some(Uuid::new_v4()),
        price: Some(dec("12")),
        profit_margin: None,
    }]);
    let error = use_case.execute(id, req).await.expect_err("missing price type");
    assert!(matches!(error, ProductError::PriceTypeNotFound(_)));
}
