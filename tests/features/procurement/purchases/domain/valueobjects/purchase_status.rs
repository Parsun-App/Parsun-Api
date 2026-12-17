use app::features::procurement::purchases::domain::valueobjects::purchase_status::PurchaseStatus;

#[test]
fn maps_db_values_and_falls_back_to_draft() {
    assert_eq!(PurchaseStatus::from_db("MANUFACTURING"), PurchaseStatus::Manufacturing);
    assert_eq!(PurchaseStatus::from_db("paid"), PurchaseStatus::Paid);
    assert_eq!(PurchaseStatus::from_db("partially_paid"), PurchaseStatus::PartiallyPaid);
    assert_eq!(PurchaseStatus::from_db("OVERDUE"), PurchaseStatus::Overdue);
    assert_eq!(PurchaseStatus::from_db("FULLY_RETURNED"), PurchaseStatus::FullyReturned);
    assert_eq!(PurchaseStatus::from_db("UNKNOWN"), PurchaseStatus::Draft);
}

#[test]
fn exposes_string_codes_and_state_predicates() {
    assert_eq!(PurchaseStatus::PartialReturn.as_str(), "PARTIAL_RETURN");
    assert!(PurchaseStatus::Draft.is_pre_confirmation());
    assert!(PurchaseStatus::Receiving.is_pre_confirmation());
    assert!(!PurchaseStatus::Confirmed.is_pre_confirmation());
    assert!(PurchaseStatus::Confirmed.has_received_stock());
    assert!(PurchaseStatus::Paid.has_received_stock());
    assert!(PurchaseStatus::Overdue.has_received_stock());
    assert!(!PurchaseStatus::Sent.has_received_stock());
    assert!(!PurchaseStatus::Cancelled.can_return());
    assert!(!PurchaseStatus::FullyReturned.can_return());
    assert!(PurchaseStatus::Draft.can_return());
    assert!(PurchaseStatus::Confirmed.can_return());
}
