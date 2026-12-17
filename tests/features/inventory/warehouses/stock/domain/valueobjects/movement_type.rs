use app::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;

#[test]
fn parses_all_movement_types_case_insensitively() {
    let cases = [
        ("ENTRY", MovementType::Entry),
        ("exit", MovementType::Exit),
        ("Adjustment", MovementType::Adjustment),
        ("TRANSFER_IN", MovementType::TransferIn),
        ("transfer_out", MovementType::TransferOut),
        ("COMPONENT_EXIT", MovementType::ComponentExit),
        ("RETURN_ENTRY", MovementType::ReturnEntry),
        ("CANCEL_ENTRY", MovementType::CancelEntry),
        ("SALE_EXIT", MovementType::SaleExit),
        ("PURCHASE_RETURN_EXIT", MovementType::PurchaseReturnExit),
    ];
    for (raw, expected) in cases {
        assert_eq!(MovementType::parse(raw), Some(expected));
        assert_eq!(expected.as_str(), raw.to_uppercase());
    }
    assert_eq!(MovementType::parse("UNKNOWN"), None);
    assert_eq!(MovementType::parse("   "), None);
}

#[test]
fn classifies_entry_and_exit_types() {
    assert!(MovementType::Entry.is_entry());
    assert!(MovementType::TransferIn.is_entry());
    assert!(MovementType::ReturnEntry.is_entry());
    assert!(MovementType::CancelEntry.is_entry());
    assert!(!MovementType::Exit.is_entry());
    assert!(!MovementType::Adjustment.is_entry());

    assert!(MovementType::Exit.is_exit());
    assert!(MovementType::TransferOut.is_exit());
    assert!(MovementType::ComponentExit.is_exit());
    assert!(MovementType::SaleExit.is_exit());
    assert!(MovementType::PurchaseReturnExit.is_exit());
    assert!(!MovementType::Entry.is_exit());
    assert!(!MovementType::Adjustment.is_exit());
}
