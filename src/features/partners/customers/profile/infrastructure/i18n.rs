use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Credit days cannot be null",
            "partners.customers.profile.errors.creditDaysCannotBeNull",
        ),
        (
            "Credit limit cannot be null",
            "partners.customers.profile.errors.creditLimitCannotBeNull",
        ),
        (
            "Customer type cannot be null",
            "partners.customers.profile.errors.customerTypeCannotBeNull",
        ),
        (
            "Credit limit must be non-negative",
            "partners.customers.profile.errors.creditLimitMustBeNonNegative",
        ),
        (
            "Credit days must be between 0 and 365",
            "partners.customers.profile.errors.creditDaysMustBeBetween0And365",
        ),
        (
            "Customer ID string cannot be null or empty",
            "partners.customers.profile.errors.customerIdStringCannotBeNullOrEmpty",
        ),
        (
            "Customer alias cannot be null or blank",
            "partners.customers.profile.errors.customerAliasCannotBeNullOrBlank",
        ),
        (
            "Customer alias must be between 2 and 100 characters",
            "partners.customers.profile.errors.customerAliasMustBeBetween2And100Characters",
        ),
        (
            "Customer code must be a positive number",
            "partners.customers.profile.errors.customerCodeMustBeAPositiveNumber",
        ),
    ],
    prefixes: &[
        (
            "Invalid Customer ID format: ",
            "partners.customers.profile.errors.theCustomerIdentifierIsInvalid",
        ),
        (
            "A customer with RIF ",
            "partners.customers.profile.errors.aCustomerWithThisTaxIdAlreadyExists",
        ),
        (
            "Customer not found with id: ",
            "partners.customers.profile.errors.customerNotFound",
        ),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
