use app::features::finance::treasury::payment_methods::domain::entity::payment_method::PaymentMethod;
use app::features::finance::treasury::payment_methods::domain::repository::payment_method_repository::PaymentMethodRepository;
use app::features::finance::treasury::payment_methods::infrastructure::persistence::adapters::PaymentMethodRepositoryAdapter;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::fixtures::unique_name;

#[laravel::test]
async fn saves_finds_lists_updates_and_deletes_payment_method(_app: Application) {
    let repository = PaymentMethodRepositoryAdapter::new();
    let code = format!("PM-{}", (Uuid::new_v4().as_u128() % 900_000) + 100_000);
    let name = unique_name("AdapterPM");
    let mut method = PaymentMethod::create(code.clone(), name.clone(), Some("Original".into())).unwrap();

    let saved = repository.save(&method).await.unwrap();
    assert_eq!(saved.id.value(), method.id.value());
    assert!(repository.find_by_code(&code).await.unwrap().is_some());
    let found = repository.find_by_id(method.id.value()).await.unwrap().unwrap();
    assert_eq!(found.name, name);
    assert!(repository.find_max_code_number().await.unwrap().is_some());

    method
        .update(unique_name("UpdatedPM"), Some("Changed".into()), Some(false))
        .unwrap();
    let updated = repository.save(&method).await.unwrap();
    assert!(!updated.is_active);
    assert_eq!(updated.description.as_deref(), Some("Changed"));

    let (rows, total) = repository
        .list(Some(&name), None, false, 0, 10, "pm.name ASC")
        .await
        .unwrap();
    assert_eq!(total, 0);
    let updated_name = updated.name.clone();
    let (rows2, total2) = repository
        .list(Some(&updated_name), Some(false), false, 0, 10, "pm.name ASC")
        .await
        .unwrap();
    assert_eq!(total2, 1);
    assert_eq!(rows2[0].0.id.value(), method.id.value());
    let _ = rows;

    assert!(!repository.has_associated_records(method.id.value()).await.unwrap());
    repository.delete(method.id.value()).await.unwrap();
    assert!(repository.find_by_id(method.id.value()).await.unwrap().is_none());
}
