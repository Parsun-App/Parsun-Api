use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Only DRAFT quotes can be converted to invoices",
            "sales.quotes.errors.onlyDraftQuotesCanBeConvertedToInvoices",
        ),
        (
            "Only DRAFT quotes can be converted to orders",
            "sales.quotes.errors.onlyDraftQuotesCanBeConvertedToOrders",
        ),
        (
            "Quote can only be deleted in DRAFT status",
            "sales.quotes.errors.quoteCanOnlyBeDeletedInDraftStatus",
        ),
        (
            "Quote can only be modified in DRAFT status",
            "sales.quotes.errors.quoteCanOnlyBeModifiedInDraftStatus",
        ),
        ("Product id cannot be null", "sales.quotes.errors.productIdCannotBeNull"),
        (
            "Warehouse id cannot be null",
            "sales.quotes.errors.warehouseIdCannotBeNull",
        ),
        (
            "Warehouse name cannot be null",
            "sales.quotes.errors.warehouseNameCannotBeNull",
        ),
        (
            "Allocated quantity must be greater than zero",
            "sales.quotes.errors.allocatedQuantityMustBeGreaterThanZero",
        ),
        (
            "Product name cannot be null",
            "sales.quotes.errors.productNameCannotBeNull",
        ),
        (
            "Product code cannot be null",
            "sales.quotes.errors.productCodeCannotBeNull",
        ),
        (
            "Unit price must be greater than zero",
            "sales.quotes.errors.unitPriceMustBeGreaterThanZero",
        ),
        (
            "quoteNumber must not be null",
            "sales.quotes.errors.quotenumberMustNotBeNull",
        ),
        (
            "customerId must not be null",
            "sales.quotes.errors.customeridMustNotBeNull",
        ),
        (
            "customerName must not be null",
            "sales.quotes.errors.customernameMustNotBeNull",
        ),
        (
            "customerRif must not be null",
            "sales.quotes.errors.customerrifMustNotBeNull",
        ),
        (
            "Cancellation reason must not be null or blank",
            "sales.quotes.errors.cancellationReasonMustNotBeNullOrBlank",
        ),
        (
            "QuoteNumber cannot be null",
            "sales.quotes.errors.quotenumberCannotBeNull",
        ),
        (
            "QuoteNumber cannot be blank",
            "sales.quotes.errors.quotenumberCannotBeBlank",
        ),
        (
            "Quote must have at least one line",
            "sales.quotes.errors.quoteMustHaveAtLeastOneLine",
        ),
        (
            "Sequence must be at most 9999",
            "sales.quotes.errors.sequenceMustBeAtMost9999",
        ),
    ],
    prefixes: &[
        (
            "At least one warehouse allocation is required for product ",
            "sales.quotes.errors.atLeastOneWarehouseAllocationIsRequiredForTheProduct",
        ),
        (
            "Allocated quantity must equal line quantity for product ",
            "sales.quotes.errors.theWarehouseAllocationMustEqualTheLineQuantity",
        ),
        ("Quote not found with id: ", "sales.quotes.errors.quoteNotFound"),
        ("Warehouse not found: ", "sales.quotes.errors.warehouseNotFound"),
        (
            "Unsupported quote action: ",
            "sales.quotes.errors.theRequestedQuoteActionIsNotSupported",
        ),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
