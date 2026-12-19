pub fn is_known(value: &str) -> bool {
    matches!(
        value,
        "PAYMENT_PENDING_APPROVAL"
            | "QUOTE_CREATED"
            | "ORDER_CREATED"
            | "QUOTE_CANCELLED"
            | "ORDER_CANCELLED"
            | "PAYMENT_APPROVED"
            | "PAYMENT_REJECTED"
            | "QUOTE_REJECTED"
            | "QUOTE_CONVERTED_TO_ORDER"
            | "QUOTE_CONVERTED_TO_INVOICE"
            | "ORDER_APPROVED"
            | "ORDER_REJECTED"
            | "ORDER_CONVERTED_TO_INVOICE"
            | "INVOICE_CREATED"
            | "INVOICE_CONFIRMED"
            | "INVOICE_CANCELLED"
            | "ACTIVITY"
    )
}
