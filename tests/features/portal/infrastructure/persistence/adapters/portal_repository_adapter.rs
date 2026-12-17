use app::features::portal::application::domain::repository::{
    CustomerRepository, PaymentRepository, ProductRepository, RefreshTokenRepository,
};
use app::features::portal::infrastructure::persistence::adapters::PostgresPortalRepository;
use laravel::testing::prelude::*;

use crate::infrastructure::web::portal_fixture;

#[laravel::test]
async fn reads_customer_profile_credit_refresh_tokens_and_catalog(_app: Application) {
    let fixture = portal_fixture(&_app, "Adapter").await;
    let repository = PostgresPortalRepository::new();

    let customer = repository
        .find_customer_auth_by_id(fixture.customer)
        .await
        .unwrap()
        .expect("customer");
    assert_eq!(customer.rif, fixture.rif);
    assert_eq!(customer.portal_access, true);

    let profile = repository
        .find_customer_profile(fixture.customer)
        .await
        .unwrap()
        .expect("profile");
    assert_eq!(profile.id, fixture.customer);
    assert_eq!(profile.credit_limit.to_f64().unwrap(), 1000.0);

    let (limit, available) = repository.customer_credit(fixture.customer).await.unwrap();
    assert_eq!(limit.to_f64().unwrap(), 1000.0);
    assert_eq!(available.to_f64().unwrap(), 1000.0);
    assert_eq!(
        repository.customer_name(fixture.customer).await.unwrap().is_empty(),
        false
    );

    let token = format!("adapter-token-{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
    repository
        .save_refresh_token(fixture.customer, &token, 3600)
        .await
        .unwrap();
    let stored = repository.find_refresh_token(&token).await.unwrap().expect("token");
    assert!(stored.valid);
    assert_eq!(stored.subject_id, fixture.customer);
    assert!(repository.revoke_refresh_token(&token).await.unwrap());
    assert!(!repository.find_refresh_token(&token).await.unwrap().unwrap().valid);

    let methods = repository.list_payment_methods().await.unwrap();
    assert!(methods.iter().any(|method| method.id == fixture.payment_method));

    let (products, total) = repository
        .list_products(fixture.customer, None, None, 0, 10)
        .await
        .unwrap();
    assert_eq!(total, 1);
    assert_eq!(products[0].id, fixture.product);
    assert!(
        repository
            .product_accessible(fixture.customer, fixture.product)
            .await
            .unwrap()
    );
}
