use app::features::partners::customers::balance::domain::valueobjects::balance_type::BalanceType;

#[test]
fn formats_all_balance_types() {
    assert_eq!(BalanceType::Advanced.as_str(), "ADVANCED");
    assert_eq!(BalanceType::Returns.as_str(), "RETURNS");
    assert_eq!(BalanceType::Payments.as_str(), "PAYMENTS");
    assert_eq!(BalanceType::Invoices.as_str(), "INVOICES");
    assert_eq!(BalanceType::Refund.as_str(), "REFUND");
    assert_eq!(BalanceType::CreditNote.as_str(), "CREDIT_NOTE");
    assert_eq!(BalanceType::Manual.as_str(), "MANUAL");
}

#[test]
fn parses_database_aliases_with_invoice_fallback() {
    assert_eq!(BalanceType::from_db("FAC"), BalanceType::Invoices);
    assert_eq!(BalanceType::from_db("chd"), BalanceType::Invoices);
    assert_eq!(BalanceType::from_db("adv"), BalanceType::Advanced);
    assert_eq!(BalanceType::from_db("RET"), BalanceType::Returns);
    assert_eq!(BalanceType::from_db("PAYMENTS"), BalanceType::Payments);
    assert_eq!(BalanceType::from_db("REF"), BalanceType::Refund);
    assert_eq!(BalanceType::from_db("CN"), BalanceType::CreditNote);
    assert_eq!(BalanceType::from_db("man"), BalanceType::Manual);
    assert_eq!(BalanceType::from_db("ADD"), BalanceType::Manual);
    assert_eq!(BalanceType::from_db("UNKNOWN"), BalanceType::Invoices);
}
