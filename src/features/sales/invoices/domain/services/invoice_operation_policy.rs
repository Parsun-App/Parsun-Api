pub fn allows_notes(status: &str) -> bool {
    matches!(status, "DRAFT" | "PENDING_PAYMENT" | "PARTIALLY_PAID")
}

pub fn allows_returns(status: &str) -> bool {
    matches!(status, "PENDING_PAYMENT" | "PARTIALLY_PAID")
}
