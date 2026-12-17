use app::features::partners::customers::profile::domain::valueobjects::customer_id::CustomerId;
use uuid::Uuid;

#[test]
fn generates_and_parses_ids() {
    let generated = CustomerId::generate();
    assert!(!generated.value().is_nil());
    let raw = Uuid::new_v4().to_string();
    assert_eq!(
        CustomerId::from(&raw).expect("parse").value(),
        Uuid::parse_str(&raw).expect("uuid")
    );
    assert!(CustomerId::from("not-a-uuid").is_err());
    assert_eq!(CustomerId::new(generated.value()).value(), generated.value());
}
