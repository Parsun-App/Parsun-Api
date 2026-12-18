use std::collections::HashMap;

use app::features::catalog::products::application::mappers::ProductMapper;
use app::features::catalog::products::domain::entity::product::Product;
use app::features::catalog::products::domain::entity::product_component::ProductComponent;
use app::features::catalog::products::domain::valueobjects::product_price::ProductPrice;
use laravel::numeric::Decimal;
use uuid::Uuid;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

#[test]
fn maps_list_response_with_prices_and_flags() {
    let category = Uuid::new_v4();
    let price_type = Uuid::new_v4();
    let mut product = Product::create(
        Some("MAP-1"),
        Some("Mapped"),
        None,
        Some(category),
        false,
        None,
        false,
        None,
        None,
        Some(dec("4.25")),
    )
    .expect("product");
    product.assign_photo("products/mapped.png".into());
    product.set_product_prices(vec![
        ProductPrice::create(Some(price_type), Some(dec("6.50")), Some(dec("20"))).expect("price"),
    ]);

    let response = ProductMapper::to_list_response(&product, "Alimentos", false, true);
    assert_eq!(response.id, product.id().to_string());
    assert_eq!(response.code, "MAP-1");
    assert_eq!(response.category_name, "Alimentos");
    assert_eq!(response.purchase_price, Some(dec("4.25")));
    assert_eq!(response.product_prices.len(), 1);
    assert_eq!(response.product_prices[0].price_type_id, price_type.to_string());
    assert_eq!(response.product_prices[0].price, dec("6.50"));
    assert!(!response.deletable);
    assert!(response.low_stock);
}

#[test]
fn maps_detail_response_with_components_and_prices() {
    let category = Uuid::new_v4();
    let price_type = Uuid::new_v4();
    let mut product = Product::create(
        Some("KIT-MAP"),
        Some("Kit"),
        Some("Contains parts"),
        Some(category),
        true,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("product");
    let component_product = Product::create(
        Some("COMP"),
        Some("Component"),
        None,
        Some(category),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("component");
    let component = ProductComponent::new(
        Uuid::new_v4(),
        product.id(),
        Some(component_product.id()),
        Some(dec("2")),
    )
    .expect("component");
    product.set_components(vec![component.clone()]).expect("set");
    product.set_product_prices(vec![
        ProductPrice::create(Some(price_type), Some(dec("20")), Some(dec("15"))).expect("price"),
    ]);
    let mut component_products = HashMap::new();
    component_products.insert(component_product.id(), component_product);
    let price_type_names = HashMap::from([(price_type, "Mayor".to_owned())]);

    let response =
        ProductMapper::to_detail_response(&product, "Alimentos", &component_products, &price_type_names, true);
    assert_eq!(response.code, "KIT-MAP");
    assert!(response.composite);
    assert!(response.deletable);
    assert_eq!(response.components.len(), 1);
    assert_eq!(response.components[0].id, component.id().to_string());
    assert_eq!(response.components[0].component_product_code, "COMP");
    assert_eq!(response.components[0].component_product_name, "Component");
    assert_eq!(response.components[0].quantity, dec("2"));
    assert_eq!(response.product_prices.len(), 1);
    assert_eq!(response.product_prices[0].price_type_name, "Mayor");
    assert_eq!(response.product_prices[0].profit_margin, Some(dec("15")));
}
