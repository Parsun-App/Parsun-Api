pub const AUDIT_ACTIONS: &[&str] = &[
    "CREATE",
    "EDIT",
    "DELETE",
    "CONFIRM",
    "CANCEL",
    "DUPLICATE",
    "ISSUE",
    "CONVERT_TO_ORDER",
    "CONVERT_TO_INVOICE",
    "PAY",
    "PAY_ALL",
    "PARTIAL_PAYMENT",
    "PAY_DIRECT",
    "PAY_WITH_VALIDATION",
    "APPROVE",
    "REJECT",
    "OPEN",
    "CLOSE",
    "RECORD_ENTRY",
    "RECORD_EXIT",
    "RECORD_MOVEMENT",
    "ADJUST",
    "TRANSFER",
    "REFUND",
    "ADVANCE",
    "TOGGLE",
    "UPLOAD_PHOTO",
    "REMOVE_PHOTO",
    "BALANCE",
];

pub fn parse(value: &str) -> Result<String, String> {
    let normalized = value.trim().to_ascii_uppercase();
    if !AUDIT_ACTIONS.contains(&normalized.as_str()) {
        return Err(format!("Unknown audit action: {value}"));
    }
    Ok(normalized)
}

pub fn label_key(action: &str) -> String {
    format!("audit.actions.{action}")
}
