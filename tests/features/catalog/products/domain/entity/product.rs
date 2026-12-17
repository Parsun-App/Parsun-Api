use app::features::catalog::products::domain::entity::product::Product;
use app::features::catalog::products::domain::entity::product_component::ProductComponent;
use app::features::catalog::products::domain::exceptions::ProductError;
use laravel::numeric::Decimal;
use uuid::Uuid;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

#[test]
fn create_normalizes_code_and_name_and_defaults_unit() {
    let category = Uuid::new_v4();
    let product = Product::create(
        Some("  sku-001  "),
        Some("  Bottle  "),
        Some("Glass bottle"),
        Some(category),
        false,
        None,
        false,
        None,
        None,
        Some(dec("12.50")),
    )
    .expect("product");

    assert_eq!(product.code(), "SKU-001");
    assert_eq!(product.name(), "Bottle");
    assert_eq!(product.description(), Some("Glass bottle"));
    assert_eq!(product.category_id(), category);
    assert_eq!(product.base_unit(), "UNIT");
    assert!(product.active());
    assert!(!product.composite());
    assert!(!product.sell_by_lot());
    assert_eq!(product.lot_type(), None);
    assert_eq!(product.units_per_lot(), None);
    assert_eq!(product.purchase_price(), Some(&dec("12.50")));
    assert!(!product.id().is_nil());
}

#[test]
fn create_rejects_blank_or_too_long_code() {
    let category = Uuid::new_v4();
    for code in [None, Some(""), Some("   ")] {
        let error = Product::create(
            code,
            Some("Name"),
            None,
            Some(category),
            false,
            None,
            false,
            None,
            None,
            None,
        )
        .expect_err("blank code");
        assert!(matches!(error, ProductError::Validation(_)));
    }
    let long = "x".repeat(51);
    let error = Product::create(
        Some(&long),
        Some("Name"),
        None,
        Some(category),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect_err("long code");
    assert!(matches!(error, ProductError::Validation(_)));
}

#[test]
fn create_rejects_blank_or_too_long_name() {
    let category = Uuid::new_v4();
    for name in [None, Some(""), Some("   ")] {
        let error = Product::create(
            Some("CODE"),
            name,
            None,
            Some(category),
            false,
            None,
            false,
            None,
            None,
            None,
        )
        .expect_err("blank name");
        assert!(matches!(error, ProductError::Validation(_)));
    }
    let long = "n".repeat(201);
    let error = Product::create(
        Some("CODE"),
        Some(&long),
        None,
        Some(category),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect_err("long name");
    assert!(matches!(error, ProductError::Validation(_)));
}

#[test]
fn create_requires_category() {
    let error = Product::create(
        Some("CODE"),
        Some("Name"),
        None,
        None,
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect_err("category");
    assert!(matches!(error, ProductError::Validation(_)));
}

#[test]
fn create_accepts_lots_only_for_unit_products_with_valid_lot_type_and_positive_units() {
    let category = Uuid::new_v4();
    let product = Product::create(
        Some("LOT-1"),
        Some("Pack"),
        None,
        Some(category),
        false,
        Some("unit"),
        true,
        Some("pack"),
        Some(12),
        None,
    )
    .expect("valid lot product");
    assert_eq!(product.lot_type(), Some("PACK"));
    assert_eq!(product.units_per_lot(), Some(12));

    let error = Product::create(
        Some("LOT-2"),
        Some("Pack"),
        None,
        Some(category),
        false,
        Some("UNIT"),
        true,
        None,
        Some(12),
        None,
    )
    .expect_err("missing lot type");
    assert!(matches!(error, ProductError::Validation(_)));

    let error = Product::create(
        Some("LOT-3"),
        Some("Pack"),
        None,
        Some(category),
        false,
        Some("UNIT"),
        true,
        Some("BOX"),
        Some(0),
        None,
    )
    .expect_err("zero units");
    assert!(matches!(error, ProductError::Validation(_)));

    let error = Product::create(
        Some("LOT-4"),
        Some("Pack"),
        None,
        Some(category),
        false,
        Some("KG"),
        true,
        Some("BOX"),
        Some(4),
        None,
    )
    .expect_err("non-unit base");
    assert!(matches!(error, ProductError::Validation(_)));
}

#[test]
fn create_clears_lot_fields_when_not_selling_by_lot() {
    let category = Uuid::new_v4();
    let product = Product::create(
        Some("NO-LOT"),
        Some("Rice"),
        None,
        Some(category),
        false,
        Some("KG"),
        false,
        Some("BAG"),
        Some(10),
        None,
    )
    .expect("product");
    assert_eq!(product.base_unit(), "KG");
    assert!(!product.sell_by_lot());
    assert_eq!(product.lot_type(), None);
    assert_eq!(product.units_per_lot(), None);
}

#[test]
fn update_replaces_fields_and_active_flag() {
    let mut product = Product::create(
        Some("SKU-1"),
        Some("Original"),
        Some("Desc"),
        Some(Uuid::new_v4()),
        false,
        None,
        false,
        None,
        None,
        Some(dec("5")),
    )
    .expect("product");
    let category = Uuid::new_v4();
    product
        .update(
            Some("Updated"),
            Some("New desc"),
            Some(category),
            Some(dec("8.50")),
            Some(false),
        )
        .expect("update");
    assert_eq!(product.name(), "Updated");
    assert_eq!(product.description(), Some("New desc"));
    assert_eq!(product.category_id(), category);
    assert_eq!(product.purchase_price(), Some(&dec("8.50")));
    assert!(!product.active());
}

#[test]
fn update_rejects_invalid_name_or_missing_category() {
    let mut product = Product::create(
        Some("SKU-2"),
        Some("Original"),
        None,
        Some(Uuid::new_v4()),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("product");
    let error = product
        .update(Some("   "), None, Some(Uuid::new_v4()), None, Some(false))
        .expect_err("blank name");
    assert!(matches!(error, ProductError::Validation(_)));
    assert_eq!(product.name(), "Original");
    assert!(product.active());

    let error = product
        .update(Some("Valid"), None, None, None, None)
        .expect_err("category required");
    assert!(matches!(error, ProductError::Validation(_)));
}

#[test]
fn update_lot_switches_between_lot_and_unit_modes() {
    let mut product = Product::create(
        Some("SKU-3"),
        Some("Units"),
        None,
        Some(Uuid::new_v4()),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("product");
    product
        .update_lot(Some(true), Some("box"), Some(6))
        .expect("enable lots");
    assert!(product.sell_by_lot());
    assert_eq!(product.lot_type(), Some("BOX"));
    assert_eq!(product.units_per_lot(), Some(6));

    product.update_lot(Some(false), None, None).expect("disable lots");
    assert!(!product.sell_by_lot());
    assert_eq!(product.lot_type(), None);
    assert_eq!(product.units_per_lot(), None);

    let error = product
        .update_lot(Some(true), Some("UNKNOWN"), Some(3))
        .expect_err("bad lot");
    assert!(matches!(error, ProductError::Validation(_)));
}

#[test]
fn composite_components_can_only_be_set_on_composite_products() {
    let category = Uuid::new_v4();
    let mut product = Product::create(
        Some("SKU-4"),
        Some("Kit"),
        None,
        Some(category),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("product");
    let component =
        ProductComponent::new(Uuid::new_v4(), product.id(), Some(Uuid::new_v4()), Some(dec("1"))).expect("component");
    let error = product
        .set_components(vec![component.clone()])
        .expect_err("not composite");
    assert!(matches!(error, ProductError::Conflict(_)));

    product.make_composite();
    assert!(product.composite());
    product.set_components(vec![component]).expect("composite");
    assert_eq!(product.components().len(), 1);
}

#[test]
fn photo_and_timestamps_helpers_work() {
    let mut product = Product::create(
        Some("SKU-5"),
        Some("Photo"),
        None,
        Some(Uuid::new_v4()),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("product");
    product.assign_photo("products/abc.png".into());
    assert_eq!(product.photo(), Some("products/abc.png"));
    product.remove_photo();
    assert_eq!(product.photo(), None);
    product.set_timestamps("2026-01-01".into(), "2026-01-02".into());
    assert_eq!(product.created_at(), "2026-01-01");
    assert_eq!(product.updated_at(), "2026-01-02");
}

#[test]
fn reconstitute_falls_back_to_unit_when_base_unit_blank() {
    let id = Uuid::new_v4();
    let category = Uuid::new_v4();
    let product = Product::reconstitute(
        id,
        "SKU".into(),
        "Name".into(),
        None,
        category,
        false,
        "   ".into(),
        false,
        None,
        None,
        true,
        None,
        None,
        Vec::new(),
        Vec::new(),
        "2026-01-01".into(),
        "2026-01-01".into(),
    );
    assert_eq!(product.id(), id);
    assert_eq!(product.base_unit(), "UNIT");
    assert!(product.active());
}
