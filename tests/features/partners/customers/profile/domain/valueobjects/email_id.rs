use app::features::partners::customers::profile::domain::valueobjects::email_id::EmailId;

#[test]
fn generates_unique_ids() {
    assert_ne!(EmailId::generate().value(), EmailId::generate().value());
}
