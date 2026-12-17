use app::features::partners::customers::profile::domain::entity::customer::CustomerError;
use app::features::partners::customers::profile::domain::valueobjects::rif::Rif;

#[test]
fn accepts_supported_prefixes_and_normalizes_uppercase() {
    for prefix in ["V", "J", "G", "E", "C", "P"] {
        let raw = format!("{prefix}-12345678-9");
        let rif = Rif::new(&raw.to_lowercase()).expect("rif");
        assert_eq!(rif.value(), raw);
    }
}

#[test]
fn rejects_invalid_rif_formats() {
    for raw in [
        "",
        " ",
        "X-12345678-9",
        "J-1234567-9",
        "J-123456789-9",
        "J-12345678-A",
        "J12345678-9",
    ] {
        assert!(matches!(Rif::new(raw), Err(CustomerError::Validation(_))), "{raw}");
    }
}
