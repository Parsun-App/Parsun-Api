use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Cannot set components on a non-composite product",
            "catalog.products.errors.cannotSetComponentsOnANonCompositeProduct",
        ),
        (
            "Product code cannot be null or blank",
            "catalog.products.errors.productCodeCannotBeNullOrBlank",
        ),
        (
            "Product code cannot exceed 50 characters",
            "catalog.products.errors.productCodeCannotExceed50Characters",
        ),
        (
            "Product name cannot be null or blank",
            "catalog.products.errors.productNameCannotBeNullOrBlank",
        ),
        (
            "Product name cannot exceed 200 characters",
            "catalog.products.errors.productNameCannotExceed200Characters",
        ),
        (
            "Component quantity must be at least 1",
            "catalog.products.errors.componentQuantityMustBeAtLeast1",
        ),
        (
            "Price cannot be negative",
            "catalog.products.errors.priceCannotBeNegative",
        ),
    ],
    prefixes: &[
        (
            "No se puede eliminar el producto ",
            "catalog.products.errors.theProductCannotBeDeletedBecauseItHasAssociatedRecords",
        ),
        (
            "Product with code already exists: ",
            "catalog.products.errors.aProductWithThisCodeAlreadyExists",
        ),
        (
            "Duplicate component in request: ",
            "catalog.products.errors.theRequestContainsADuplicateComponent",
        ),
        (
            "Composite product with id ",
            "catalog.products.errors.aCompositeProductCannotBeUsedAsAComponent",
        ),
        ("Product not found with id: ", "catalog.products.errors.productNotFound"),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
