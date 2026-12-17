use app::features::catalog::products::domain::exceptions::ProductError;
use app::features::catalog::products::domain::valueobjects::product_price::ProductPrice;
use laravel::numeric::Decimal;
use uuid::Uuid;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

#[test]
fn create_requires_price_type_and_price() {
    let error = ProductPrice::create(None, Some(dec("10")), None).expect_err("missing type");
    assert!(matches!(error, ProductError::Validation(_)));

    let error = ProductPrice::create(Some(Uuid::new_v4()), None, None).expect_err("missing price");
    assert!(matches!(error, ProductError::Validation(_)));
}

#[test]
fn create_rejects_negative_price() {
    let error = ProductPrice::create(Some(Uuid::new_v4()), Some(dec("-0.01")), None).expect_err("negative");
    assert!(matches!(error, ProductError::Validation(_)));

    let zero = ProductPrice::create(Some(Uuid::new_v4()), Some(dec("0")), None).expect("zero allowed");
    assert_eq!(zero.price(), &dec("0"));
    assert_eq!(zero.id(), None);
}

#[test]
fn create_validates_profit_margin_range() {
    let price_type_id = Uuid::new_v4();
    for margin in ["-1", "100.01", "150"] {
        let error = ProductPrice::create(Some(price_type_id), Some(dec("10")), Some(dec(margin)))
            .expect_err("margin out of range");
        assert!(matches!(error, ProductError::Validation(_)));
    }

    let low = ProductPrice::create(Some(price_type_id), Some(dec("10")), Some(dec("0"))).expect("0");
    let high = ProductPrice::create(Some(price_type_id), Some(dec("10")), Some(dec("100"))).expect("100");
    assert_eq!(low.profit_margin(), Some(&dec("0")));
    assert_eq!(high.profit_margin(), Some(&dec("100")));
}

#[test]
fn reconstitute_preserves_id_and_values() {
    let id = Uuid::new_v4();
    let price_type_id = Uuid::new_v4();
    let price = ProductPrice::reconstitute(id, price_type_id, dec("20.5"), Some(dec("10")));
    assert_eq!(price.id(), Some(id));
    assert_eq!(price.price_type_id(), price_type_id);
    assert_eq!(price.price(), &dec("20.5"));
    assert_eq!(price.profit_margin(), Some(&dec("10")));
}
