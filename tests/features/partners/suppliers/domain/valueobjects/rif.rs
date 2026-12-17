use app::features::partners::suppliers::domain::entity::supplier::SupplierError;
use app::features::partners::suppliers::domain::valueobjects::rif::Rif;

#[test]
fn accepts_supported_prefixes_and_normalizes_uppercase() {
    for prefix in ["V", "J", "G", "E", "C", "P"] {
        let raw = format!("{prefix}-12345678-9");
        assert_eq!(Rif::new(&raw.to_lowercase()).expect("rif").value(), raw);
    }
}

#[test]
fn rejects_invalid_rif_formats() {
    for raw in ["", " ", "X-12345678-9", "J-1234-9", "J-12345678-A"] {
        assert!(matches!(Rif::new(raw), Err(SupplierError::Validation(_))), "{raw}");
    }
}
