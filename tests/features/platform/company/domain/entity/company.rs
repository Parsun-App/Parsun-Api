use app::features::platform::company::domain::entity::company::{Address, Company, INSTALLATION_ID, clean};

#[test]
fn clean_trims_and_drops_blank_values() {
    assert_eq!(clean(Some("  Parsun  ")), Some("Parsun".to_owned()));
    assert_eq!(clean(Some("   ")), None);
    assert_eq!(clean(Some("")), None);
    assert_eq!(clean(None), None);
}

#[test]
fn installation_id_is_the_fixed_company_uuid() {
    assert_eq!(INSTALLATION_ID.to_string(), "92000000-0000-0000-0000-000000000001");
}

#[test]
fn company_serializes_with_camel_case_keys() {
    let company = Company {
        id: INSTALLATION_ID,
        legal_name: "Parsun Demo, C.A.".to_owned(),
        trade_name: Some("Parsun Demo".to_owned()),
        tax_id: Some("J-1".to_owned()),
        email: None,
        phone: None,
        website: None,
        address: Address {
            street: Some("Avenida Principal".to_owned()),
            city: Some("Caracas".to_owned()),
            region: None,
            country: Some("Venezuela".to_owned()),
            postal_code: Some("1010".to_owned()),
        },
        logo_path: None,
        pdf_logo_path: None,
    };

    let value = serde_json::to_value(&company).expect("serialized company");
    assert_eq!(value["legalName"], "Parsun Demo, C.A.");
    assert_eq!(value["address"]["postalCode"], "1010");
    assert!(value.get("legal_name").is_none());
}
