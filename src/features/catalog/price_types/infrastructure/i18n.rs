use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Price type name cannot be null or blank",
            "catalog.price_types.errors.priceTypeNameCannotBeNullOrBlank",
        ),
        (
            "Price type name cannot exceed 100 characters",
            "catalog.price_types.errors.priceTypeNameCannotExceed100Characters",
        ),
    ],
    prefixes: &[
        (
            "Price type with name already exists: ",
            "catalog.price_types.errors.aPriceTypeWithThisNameAlreadyExists",
        ),
        (
            "Price type is in use by products and cannot be deleted: ",
            "catalog.price_types.errors.thePriceTypeCannotBeDeletedBecauseItIsUsedByProducts",
        ),
        (
            "Price type not found with id: ",
            "catalog.price_types.errors.priceTypeNotFound",
        ),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
