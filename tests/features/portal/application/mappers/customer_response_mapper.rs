use app::features::portal::application::domain::entity::{
    Address, Customer, CustomerProfile, Notification, PaymentMethod, Product,
};
use app::features::portal::application::mappers::customer_response_mapper::CustomerResponseMapper;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[test]
fn maps_customer_summary_and_profile() {
    let id = Uuid::new_v4();
    let customer = Customer {
        id,
        legal_name: "Cliente".into(),
        rif: "J-12345678-9".into(),
        alias: Some("Alias".into()),
        email: Some("a@b.c".into()),
        portal_password: None,
        active: true,
        portal_access: true,
        price_type_id: None,
        payment_type: Some("CREDIT".into()),
        created_at: String::new(),
        updated_at: String::new(),
    };
    let summary = CustomerResponseMapper::to_summary(&customer);
    assert_eq!(summary.id, id);
    assert_eq!(summary.legal_name, "Cliente");

    let profile = CustomerProfile {
        id,
        code: 5,
        legal_name: "Cliente".into(),
        kind: "BUSINESS".into(),
        rif: "J-12345678-9".into(),
        alias: Some("Alias".into()),
        payment_type: "CREDIT".into(),
        credit_days: 30,
        credit_limit: Decimal::from(1000),
        current_balance: Decimal::from(100),
        active: true,
        portal_access: true,
        price_type_id: None,
        notes: Some("note".into()),
        emails: vec!["a@b.c".into()],
        phones: vec!["+58".into()],
        addresses: vec![Address {
            id: Uuid::new_v4(),
            customer_id: id,
            address: "Calle 1".into(),
            billing: true,
            active: true,
        }],
    };
    let mapped = CustomerResponseMapper::to_profile(&profile);
    assert_eq!(mapped.code, 5);
    assert_eq!(mapped.credit_limit, 1000.0);
    assert_eq!(mapped.current_balance, 100.0);
    assert_eq!(mapped.addresses.len(), 1);
}

#[test]
fn maps_product_notification_and_payment_method() {
    let product = Product {
        id: Uuid::new_v4(),
        code: "P1".into(),
        name: "Producto".into(),
        description: None,
        category_id: None,
        category_name: "Cat".into(),
        active: true,
        photo: None,
        price: Decimal::from(25),
        available_stock: Decimal::from(4),
    };
    let mapped = CustomerResponseMapper::to_product(&product);
    assert_eq!(mapped.price, 25.0);
    assert_eq!(mapped.available_stock, 4.0);

    let notification = Notification {
        id: Uuid::new_v4(),
        kind: "ORDER_CREATED".into(),
        title: "T".into(),
        message: "M".into(),
        title_key: None,
        message_key: None,
        message_arguments: vec![],
        reference_type: Some("ORDER".into()),
        reference_id: Some(Uuid::new_v4()),
        is_read: false,
        created_at: "now".into(),
        read_at: None,
    };
    assert!(!CustomerResponseMapper::to_notification(&notification).is_read);

    let method = PaymentMethod {
        id: Uuid::new_v4(),
        code: "PM-1".into(),
        name: "Cash".into(),
        description: None,
        active: true,
        created_at: String::new(),
        updated_at: String::new(),
    };
    assert!(CustomerResponseMapper::to_payment_method(&method).is_active);
    assert_eq!(CustomerResponseMapper::empty_dashboard().pending_invoices, 0);
}
