use app::features::catalog::products::domain::exceptions::composite_product_cannot_be_component_exception::CompositeProductCannotBeComponentException;
use app::features::catalog::products::domain::exceptions::duplicate_product_code_exception::DuplicateProductCodeException;
use app::features::catalog::products::domain::exceptions::duplicate_product_component_exception::DuplicateProductComponentException;
use app::features::catalog::products::domain::exceptions::product_error::ProductError;
use app::features::catalog::products::domain::exceptions::product_has_associated_records_exception::ProductHasAssociatedRecordsException;
use app::features::catalog::products::domain::exceptions::product_has_stock_exception::ProductHasStockException;
use app::features::catalog::products::domain::exceptions::product_not_found_exception::ProductNotFoundException;
use app::features::catalog::products::domain::exceptions::product_referenced_exception::ProductReferencedException;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[test]
fn product_error_variants_render_messages() {
    let id = Uuid::new_v4();
    assert!(ProductError::NotFound(id).to_string().contains(&id.to_string()));
    assert!(ProductError::DuplicateCode("SKU".into()).to_string().contains("SKU"));
    assert!(
        ProductError::DuplicateComponent(id)
            .to_string()
            .contains(&id.to_string())
    );
    assert!(
        ProductError::CompositeCannotBeComponent(id)
            .to_string()
            .contains(&id.to_string())
    );
    assert!(
        ProductError::HasAssociatedRecords(id)
            .to_string()
            .contains(&id.to_string())
    );
    assert!(ProductError::HasStock(id).to_string().contains(&id.to_string()));
    assert!(ProductError::CategoryNotFound(id).to_string().contains(&id.to_string()));
    assert!(
        ProductError::PriceTypeNotFound(id)
            .to_string()
            .contains(&id.to_string())
    );
    assert_eq!(ProductError::CustomerNotFound("missing".into()).to_string(), "missing");
    assert_eq!(ProductError::Validation("bad".into()).to_string(), "bad");
    assert_eq!(ProductError::Conflict("taken".into()).to_string(), "taken");
    assert!(ProductError::Infrastructure("boom".into()).to_string().contains("boom"));
}

#[test]
fn product_error_from_laravel_error_becomes_infrastructure() {
    let error: ProductError =
        laravel::Error::new(500, std::io::Error::new(std::io::ErrorKind::Other, "db down")).into();
    assert!(matches!(error, ProductError::Infrastructure(message) if message.contains("db down")));
}

#[test]
fn dedicated_exception_structs_render_messages() {
    let id = Uuid::new_v4();
    assert!(
        CompositeProductCannotBeComponentException(id)
            .to_string()
            .contains(&id.to_string())
    );
    assert!(DuplicateProductCodeException("SKU".into()).to_string().contains("SKU"));
    assert!(
        DuplicateProductComponentException(id)
            .to_string()
            .contains(&id.to_string())
    );
    assert!(
        ProductHasAssociatedRecordsException(id)
            .to_string()
            .contains(&id.to_string())
    );
    assert!(ProductHasStockException(id).to_string().contains(&id.to_string()));
    assert!(ProductNotFoundException(id).to_string().contains(&id.to_string()));
    let referenced = ProductReferencedException::new(id);
    assert_eq!(referenced.product_id, id);
    assert!(referenced.to_string().contains(&id.to_string()));
    let _ = Decimal::from(0);
}
