use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Category name cannot be null or blank",
            "catalog.categories.errors.categoryNameCannotBeNullOrBlank",
        ),
        (
            "Category name must be at least 2 characters",
            "catalog.categories.errors.categoryNameMustBeAtLeast2Characters",
        ),
        (
            "Category name cannot exceed 100 characters",
            "catalog.categories.errors.categoryNameCannotExceed100Characters",
        ),
        (
            "Category description cannot exceed 300 characters",
            "catalog.categories.errors.categoryDescriptionCannotExceed300Characters",
        ),
    ],
    prefixes: &[
        (
            "Category with name already exists: ",
            "catalog.categories.errors.aCategoryWithThisNameAlreadyExists",
        ),
        (
            "Cannot deactivate category with id ",
            "catalog.categories.errors.theCategoryCannotBeDeactivatedBecauseItHasActiveProducts",
        ),
        (
            "Category not found with id: ",
            "catalog.categories.errors.categoryNotFound",
        ),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
