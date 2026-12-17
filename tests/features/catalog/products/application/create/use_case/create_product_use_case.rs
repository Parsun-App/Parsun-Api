use app::features::catalog::products::application::create::request::create_product_request::{
    ComponentRequest, CreateProductRequest,
};
use app::features::catalog::products::application::create::use_case::CreateProductUseCase;
use app::features::catalog::products::application::dto::request::ProductPriceRequest;
use app::features::catalog::products::domain::exceptions::ProductError;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::products::domain::repository::product_repository::FakeProductRepository;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

fn repository() -> FakeProductRepository {
    let repository = FakeProductRepository::new();
    repository.add_category(Uuid::nil(), "Alimentos");
    repository
}

fn request(category_id: Uuid) -> CreateProductRequest {
    CreateProductRequest {
        code: Some("SKU-1".into()),
        name: Some("  Rice  ".into()),
        description: Some("White rice".into()),
        category_id: Some(category_id),
        composite: None,
        purchase_price: Some(dec("10")),
        components: None,
        product_prices: None,
        base_unit: None,
        sell_by_lot: None,
        lot_type: None,
        units_per_lot: None,
    }
}

#[tokio::test]
async fn creates_product_with_generated_code_and_defaults() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    repository.add_category(category_id, "Alimentos");
    let use_case = CreateProductUseCase::new(repository.clone());

    let mut req = request(category_id);
    req.code = None;
    let response = use_case.execute(req).await.expect("created");

    assert_eq!(response.code, "PRD-00001");
    assert_eq!(response.name, "Rice");
    assert_eq!(response.category_name, "Alimentos");
    assert_eq!(response.base_unit, "UNIT");
    assert!(response.active);
    assert!(response.deletable);
    assert_eq!(response.purchase_price, Some(dec("10")));
    assert_eq!(repository.stored().len(), 1);
    assert_eq!(repository.stored()[0].code(), "PRD-00001");
}

#[tokio::test]
async fn creates_product_with_prices_and_exposes_price_type_names() {
    let repository = repository();
    let category_id = Uuid::nil();
    let price_type_id = Uuid::new_v4();
    repository.add_price_type(price_type_id, "Mayor");
    let use_case = CreateProductUseCase::new(repository.clone());

    let mut req = request(category_id);
    req.product_prices = Some(vec![ProductPriceRequest {
        price_type_id: Some(price_type_id),
        price: Some(dec("15.5")),
        profit_margin: Some(dec("25")),
    }]);
    let response = use_case.execute(req).await.expect("created");

    assert_eq!(response.product_prices.len(), 1);
    assert_eq!(response.product_prices[0].price_type_name, "Mayor");
    assert_eq!(response.product_prices[0].price, dec("15.5"));
    assert_eq!(response.product_prices[0].profit_margin, Some(dec("25")));
    assert_eq!(repository.stored()[0].product_prices().len(), 1);
}

#[tokio::test]
async fn rejects_missing_category_and_missing_price_type() {
    let repository = repository();
    let use_case = CreateProductUseCase::new(repository.clone());

    let error = use_case
        .execute(request(Uuid::new_v4()))
        .await
        .expect_err("category missing");
    assert!(
        matches!(error, ProductError::CategoryNotFound(id) if id == Uuid::new_v4())
            || matches!(error, ProductError::CategoryNotFound(_))
    );

    let mut req = request(Uuid::nil());
    req.product_prices = Some(vec![ProductPriceRequest {
        price_type_id: Some(Uuid::new_v4()),
        price: Some(dec("1")),
        profit_margin: None,
    }]);
    let error = use_case.execute(req).await.expect_err("price type missing");
    assert!(matches!(error, ProductError::PriceTypeNotFound(_)));
}

#[tokio::test]
async fn rejects_duplicate_code_and_invalid_fields() {
    let repository = repository();
    let use_case = CreateProductUseCase::new(repository.clone());
    use_case.execute(request(Uuid::nil())).await.expect("first");

    let error = use_case.execute(request(Uuid::nil())).await.expect_err("duplicate");
    assert!(matches!(error, ProductError::DuplicateCode(code) if code == "SKU-1"));

    let mut req = request(Uuid::nil());
    req.code = Some("SKU-2".into());
    req.name = Some("   ".into());
    let error = use_case.execute(req).await.expect_err("blank name");
    assert!(matches!(error, ProductError::Validation(_)));
}

#[tokio::test]
async fn validates_units_and_sell_by_lot_settings() {
    let repository = repository();
    let use_case = CreateProductUseCase::new(repository.clone());

    let mut req = request(Uuid::nil());
    req.code = Some("UNIT-OFF".into());
    req.base_unit = Some("KG".into());
    repository.set_units_enabled(false);
    let error = use_case.execute(req).await.expect_err("units disabled");
    assert!(matches!(error, ProductError::Validation(_)));
    repository.set_units_enabled(true);
    repository.disable_unit("KG");
    let mut req = request(Uuid::nil());
    req.code = Some("UNIT-UNKNOWN".into());
    req.base_unit = Some("KG".into());
    let error = use_case.execute(req).await.expect_err("unknown unit");
    assert!(matches!(error, ProductError::Validation(_)));

    repository.set_sell_by_lot_enabled(false);
    let mut req = request(Uuid::nil());
    req.code = Some("LOT-OFF".into());
    req.sell_by_lot = Some(true);
    req.lot_type = Some("BOX".into());
    req.units_per_lot = Some(5);
    let error = use_case.execute(req).await.expect_err("lot disabled");
    assert!(matches!(error, ProductError::Validation(_)));
}

#[tokio::test]
async fn creates_composite_product_with_components() {
    let repository = repository();
    let component = app::features::catalog::products::domain::entity::product::Product::create(
        Some("COMP-1"),
        Some("Component"),
        None,
        Some(Uuid::nil()),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("component");
    repository.add_product(component.clone());
    let component_id = component.id();
    let use_case = CreateProductUseCase::new(repository.clone());

    let mut req = request(Uuid::nil());
    req.code = Some("KIT-1".into());
    req.composite = Some(true);
    req.components = Some(vec![ComponentRequest {
        component_product_id: Some(component_id),
        quantity: Some(dec("2")),
    }]);
    let response = use_case.execute(req).await.expect("created composite");

    assert!(response.composite);
    assert_eq!(response.components.len(), 1);
    assert_eq!(response.components[0].component_product_id, component_id.to_string());
    assert_eq!(response.components[0].component_product_code, "COMP-1");
    assert_eq!(response.components[0].component_product_name, "Component");
    assert_eq!(response.components[0].quantity, dec("2"));
    assert_eq!(repository.stored().len(), 2);
}

#[tokio::test]
async fn rejects_invalid_components() {
    let repository = repository();
    let composite = app::features::catalog::products::domain::entity::product::Product::create(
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
    let simple = app::features::catalog::products::domain::entity::product::Product::create(
        Some("SIMPLE"),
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
    let use_case = CreateProductUseCase::new(repository.clone());

    let mut req = request(Uuid::nil());
    req.code = Some("KIT-DUP".into());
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
    let error = use_case.execute(req).await.expect_err("duplicate component");
    assert!(matches!(error, ProductError::DuplicateComponent(_)));

    let mut req = request(Uuid::nil());
    req.code = Some("KIT-COMP".into());
    req.composite = Some(true);
    req.components = Some(vec![ComponentRequest {
        component_product_id: Some(composite.id()),
        quantity: Some(dec("1")),
    }]);
    let error = use_case.execute(req).await.expect_err("composite component");
    assert!(matches!(error, ProductError::CompositeCannotBeComponent(_)));

    let mut req = request(Uuid::nil());
    req.code = Some("KIT-MISSING".into());
    req.composite = Some(true);
    req.components = Some(vec![ComponentRequest {
        component_product_id: Some(Uuid::new_v4()),
        quantity: Some(dec("1")),
    }]);
    let error = use_case.execute(req).await.expect_err("missing component");
    assert!(matches!(error, ProductError::NotFound(_)));

    let mut req = request(Uuid::nil());
    req.code = Some("KIT-QTY".into());
    req.composite = Some(true);
    req.components = Some(vec![ComponentRequest {
        component_product_id: Some(simple.id()),
        quantity: None,
    }]);
    let error = use_case.execute(req).await.expect_err("missing quantity");
    assert!(matches!(error, ProductError::Validation(_)));
}

#[tokio::test]
async fn ignores_components_for_non_composite_products() {
    let repository = repository();
    let use_case = CreateProductUseCase::new(repository.clone());
    let mut req = request(Uuid::nil());
    req.code = Some("SIMPLE".into());
    req.composite = Some(false);
    req.components = Some(vec![ComponentRequest {
        component_product_id: Some(Uuid::new_v4()),
        quantity: Some(dec("1")),
    }]);
    let response = use_case.execute(req).await.expect("created");
    assert!(!response.composite);
    assert!(response.components.is_empty());
}
