use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Invalid RIF format. Expected format: X-XXXXXXXX-X (e.g., J-12345678-9)",
            "partners.suppliers.errors.invalidRifFormatExpectedFormatXXxxxxxxxXEGJ123456789",
        ),
        (
            "Legal name cannot be null",
            "partners.suppliers.errors.legalNameCannotBeNull",
        ),
        ("RIF cannot be null", "partners.suppliers.errors.rifCannotBeNull"),
        ("Alias cannot be null", "partners.suppliers.errors.aliasCannotBeNull"),
        (
            "Supplier type cannot be null",
            "partners.suppliers.errors.supplierTypeCannotBeNull",
        ),
        (
            "Email ID cannot be null",
            "partners.suppliers.errors.emailIdCannotBeNull",
        ),
        (
            "Supplier ID cannot be null",
            "partners.suppliers.errors.supplierIdCannotBeNull",
        ),
        (
            "Email address cannot be null",
            "partners.suppliers.errors.emailAddressCannotBeNull",
        ),
        (
            "Phone ID cannot be null",
            "partners.suppliers.errors.phoneIdCannotBeNull",
        ),
        (
            "Phone number cannot be null",
            "partners.suppliers.errors.phoneNumberCannotBeNull",
        ),
        (
            "Address ID cannot be null",
            "partners.suppliers.errors.addressIdCannotBeNull",
        ),
        (
            "Address cannot be null or blank",
            "partners.suppliers.errors.addressCannotBeNullOrBlank",
        ),
        (
            "Email address cannot be null or blank",
            "partners.suppliers.errors.emailAddressCannotBeNullOrBlank",
        ),
        (
            "Supplier code must be a positive number",
            "partners.suppliers.errors.supplierCodeMustBeAPositiveNumber",
        ),
        (
            "Legal name cannot be null or blank",
            "partners.suppliers.errors.legalNameCannotBeNullOrBlank",
        ),
        (
            "Legal name must be between 2 and 200 characters",
            "partners.suppliers.errors.legalNameMustBeBetween2And200Characters",
        ),
        (
            "Supplier alias cannot be null or blank",
            "partners.suppliers.errors.supplierAliasCannotBeNullOrBlank",
        ),
        (
            "Supplier alias must not exceed 100 characters",
            "partners.suppliers.errors.supplierAliasMustNotExceed100Characters",
        ),
        (
            "Supplier ID string cannot be null or empty",
            "partners.suppliers.errors.supplierIdStringCannotBeNullOrEmpty",
        ),
        (
            "RIF cannot be null or blank",
            "partners.suppliers.errors.rifCannotBeNullOrBlank",
        ),
        (
            "Phone number cannot be null or blank",
            "partners.suppliers.errors.phoneNumberCannotBeNullOrBlank",
        ),
    ],
    prefixes: &[
        (
            "Invalid email address format: ",
            "partners.suppliers.errors.theEmailAddressFormatIsInvalid",
        ),
        (
            "Invalid Supplier ID format: ",
            "partners.suppliers.errors.theSupplierIdentifierIsInvalid",
        ),
        (
            "No se puede eliminar el proveedor ",
            "partners.suppliers.errors.theSupplierCannotBeDeletedBecauseItHasAssociatedRecords",
        ),
        (
            "Supplier not found with id: ",
            "partners.suppliers.errors.supplierNotFound",
        ),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
