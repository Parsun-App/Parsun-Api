const ENTITIES: &[&str] = &[
    "QUOTE",
    "ORDER",
    "PURCHASE",
    "PRODUCT",
    "CATEGORY",
    "PRICE_TYPE",
    "WAREHOUSE",
    "INVOICE",
    "RETURN",
    "CREDIT_NOTE",
    "DEBIT_NOTE",
    "RECEIVABLE",
    "PAYMENT",
    "PAYMENT_METHOD",
    "CUSTOMER",
    "SUPPLIER",
    "USER",
    "ROLE",
    "DEPARTMENT",
    "COMPANY",
];

pub fn contains(reference_type: &str) -> bool {
    ENTITIES.contains(&reference_type)
}
