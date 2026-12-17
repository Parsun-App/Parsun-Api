use app::features::catalog::products::domain::entity::product_component::ProductComponent;
use app::features::catalog::products::domain::exceptions::ProductError;
use laravel::numeric::Decimal;
use uuid::Uuid;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

#[test]
fn new_requires_component_and_quantity() {
    let parent = Uuid::new_v4();
    let component = Uuid::new_v4();

    let error = ProductComponent::new(Uuid::new_v4(), parent, None, Some(dec("1"))).expect_err("missing component");
    assert!(matches!(error, ProductError::Validation(_)));

    let error = ProductComponent::new(Uuid::new_v4(), parent, Some(component), None).expect_err("missing quantity");
    assert!(matches!(error, ProductError::Validation(_)));
}

#[test]
fn new_requires_quantity_at_least_minimum_fraction() {
    let parent = Uuid::new_v4();
    let component = Uuid::new_v4();

    for quantity in ["0", "-1", "0.0000"] {
        let error = ProductComponent::new(Uuid::new_v4(), parent, Some(component), Some(dec(quantity)))
            .expect_err("non-positive quantity");
        assert!(matches!(error, ProductError::Validation(_)));
    }

    let ok = ProductComponent::new(Uuid::new_v4(), parent, Some(component), Some(dec("0.0001")))
        .expect("minimum quantity accepted");
    assert_eq!(ok.quantity(), &dec("0.0001"));
    assert_eq!(ok.parent_product_id(), parent);
    assert_eq!(ok.component_product_id(), component);
}

#[test]
fn reconstitute_preserves_values() {
    let id = Uuid::new_v4();
    let parent = Uuid::new_v4();
    let component = Uuid::new_v4();
    let entity = ProductComponent::reconstitute(id, parent, component, dec("2.5"));
    assert_eq!(entity.id(), id);
    assert_eq!(entity.parent_product_id(), parent);
    assert_eq!(entity.component_product_id(), component);
    assert_eq!(entity.quantity(), &dec("2.5"));
}
