const MUTATING: &[&str] = &[
    "CREATE",
    "EDIT",
    "DELETE",
    "CONFIRM",
    "CANCEL",
    "DUPLICATE",
    "CONVERT_TO_ORDER",
    "CONVERT_TO_INVOICE",
    "OPEN",
    "CLOSE",
    "RECORD_ENTRY",
    "RECORD_EXIT",
    "BALANCE",
    "PAY_ALL",
    "PARTIAL_PAYMENT",
    "PAY_DIRECT",
    "PAY_WITH_VALIDATION",
    "APPROVE_PAYMENT",
    "REJECT_PAYMENT",
    "REFUND",
    "ADVANCE",
    "TOGGLE_ACTIVE",
];

pub fn is_mutating(action: &str) -> bool {
    MUTATING.contains(&action)
}
