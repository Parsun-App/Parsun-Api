use app::features::finance::treasury::payments::collection::domain::entity::payment::Payment;
use app::features::finance::treasury::payments::collection::domain::valueobjects::payment_source::PaymentSource;
use app::features::finance::treasury::payments::collection::domain::valueobjects::payment_status::PaymentStatus;
use app::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

use crate::treasury::infrastructure::web::{
    add_stock, create_customer, create_invoice, create_payment_method, create_product, create_warehouse,
};

#[laravel::test]
async fn saves_queries_and_deletes_collection_payment(_app: Application) {
    let warehouse = create_warehouse(&_app, "AdapterPay").await;
    let product = create_product(&_app, "AdapterPayProduct").await;
    add_stock(&_app, warehouse, product, 5.0).await;
    let (customer, _) = create_customer(&_app, "AdapterPayCustomer", false, warehouse).await;
    let invoice = create_invoice(&_app, customer, product, warehouse, 1.0, 75.0).await;
    let method = create_payment_method(&_app, &crate::support::fixtures::unique_name("AdapterPayPM")).await;
    let repository = PaymentRepositoryAdapter::new();

    assert!(repository.customer_exists(customer).await.unwrap());
    let snapshot = repository.invoice_snapshot(invoice).await.unwrap().unwrap();
    assert_eq!(snapshot.customer_id, customer);
    assert_eq!(snapshot.total, Decimal::from(75));

    let payment = Payment::create(
        format!("PAY-T-{}", &uuid::Uuid::new_v4().simple().to_string()[..6]),
        customer,
        Decimal::from(30),
        Decimal::from(0),
        Some(method),
        PaymentSource::PaymentMethod,
        Some("ADAPTER-REF".into()),
        "2026-12-16".into(),
        Some("Adapter payment".into()),
        None,
        None,
        PaymentStatus::Pending,
        Some(invoice),
        None,
        "2026-12-16T10:00:00".into(),
    )
    .unwrap();
    let saved = repository.save(&payment).await.unwrap();
    assert_eq!(saved.id, payment.id);
    assert_eq!(repository.count_by_payment_method(method).await.unwrap(), 1);

    let found = repository.find_by_id(payment.id).await.unwrap().unwrap();
    assert_eq!(found.amount, Decimal::from(30));
    assert_eq!(found.reference_number.as_deref(), Some("ADAPTER-REF"));

    let (rows, total) = repository
        .find_page_with_filters(
            Some("2026-12-01".into()),
            Some("2026-12-31".into()),
            Some(customer),
            Some("PENDING".into()),
            Some("ADAPTER".into()),
            0,
            10,
            None,
            None,
        )
        .await
        .unwrap();
    assert_eq!(total, 1);
    assert_eq!(rows.len(), 1);

    repository.delete_by_id(payment.id).await.unwrap();
    assert!(repository.find_by_id(payment.id).await.unwrap().is_none());
}
