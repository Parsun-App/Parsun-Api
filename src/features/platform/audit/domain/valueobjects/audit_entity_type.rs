pub const ENTITY_TYPES: &[&str] = &[
    "QUOTE",
    "ORDER",
    "PURCHASE",
    "INVOICE",
    "INVOICE_LINE",
    "RETURN",
    "CREDIT_NOTE",
    "DEBIT_NOTE",
    "PAYMENT",
    "PAYMENT_ALLOCATION",
    "RECEIVABLE",
    "PRODUCT",
    "CATEGORY",
    "PRICE_TYPE",
    "WAREHOUSE",
    "CUSTOMER",
    "SUPPLIER",
    "USER",
    "ROLE",
    "DEPARTMENT",
    "COMPANY",
    "PAYMENT_METHOD",
];

pub fn parse(value: Option<&str>) -> Result<Option<String>, String> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let normalized = value.to_ascii_uppercase();
    if !ENTITY_TYPES.contains(&normalized.as_str()) {
        return Err(format!("Unknown audit entity type: {value}"));
    }
    Ok(Some(normalized))
}
