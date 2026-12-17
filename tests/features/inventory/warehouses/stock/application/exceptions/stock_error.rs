use app::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::application::exceptions::insufficient_stock_exception::InsufficientStockException;
use app::features::inventory::warehouses::stock::application::exceptions::product_not_in_warehouse_exception::ProductNotInWarehouseException;
use laravel::numeric::Decimal;
use uuid::Uuid;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

#[test]
fn stock_error_renders_messages() {
    let product = Uuid::new_v4();
    let warehouse = Uuid::new_v4();
    assert!(
        StockError::ProductNotFound(product)
            .to_string()
            .contains(&product.to_string())
    );
    assert!(
        StockError::WarehouseNotFound(warehouse)
            .to_string()
            .contains(&warehouse.to_string())
    );
    assert!(
        StockError::WarehouseNotActive(warehouse)
            .to_string()
            .contains(&warehouse.to_string())
    );
    let insufficient = StockError::InsufficientStock {
        product_id: product,
        warehouse_id: warehouse,
        available: dec("2"),
        requested: dec("5"),
    };
    let message = insufficient.to_string();
    assert!(message.contains(&product.to_string()));
    assert!(message.contains(&warehouse.to_string()));
    assert!(message.contains("2"));
    assert!(message.contains("5"));

    let missing = StockError::ProductNotInWarehouse {
        product_id: product,
        warehouse_id: warehouse,
    };
    assert!(missing.to_string().contains(&product.to_string()));
    assert_eq!(StockError::Validation("bad".into()).to_string(), "bad");
    assert!(StockError::Infrastructure("boom".into()).to_string().contains("boom"));
}

#[test]
fn stock_error_converts_from_warehouse_and_laravel_errors() {
    let id = Uuid::new_v4();
    assert!(matches!(
        StockError::from(WarehouseError::NotFound(id)),
        StockError::WarehouseNotFound(found) if found == id
    ));
    assert!(matches!(
        StockError::from(WarehouseError::NotActive(id)),
        StockError::WarehouseNotActive(found) if found == id
    ));
    assert!(matches!(
        StockError::from(WarehouseError::Validation("bad".into())),
        StockError::Validation(message) if message == "bad"
    ));
    assert!(matches!(
        StockError::from(WarehouseError::DuplicateCode("WH".into())),
        StockError::Infrastructure(_)
    ));
    let from_laravel: StockError =
        laravel::Error::new(500, std::io::Error::new(std::io::ErrorKind::Other, "boom")).into();
    assert!(matches!(from_laravel, StockError::Infrastructure(_)));
}

#[test]
fn dedicated_exception_structs_render_messages() {
    let product = Uuid::new_v4();
    let warehouse = Uuid::new_v4();
    let insufficient = InsufficientStockException {
        product_id: product,
        warehouse_id: warehouse,
        available: dec("1"),
        requested: dec("2"),
    };
    assert!(insufficient.to_string().contains(&product.to_string()));
    let missing = ProductNotInWarehouseException {
        product_id: product,
        warehouse_id: warehouse,
    };
    assert!(missing.to_string().contains(&warehouse.to_string()));
}
