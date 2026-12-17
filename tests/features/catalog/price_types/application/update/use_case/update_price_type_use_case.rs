use app::features::catalog::price_types::application::exceptions::PriceTypeError;
use app::features::catalog::price_types::application::update::request::UpdatePriceTypeRequest;
use app::features::catalog::price_types::application::update::use_case::UpdatePriceTypeUseCase;
use app::features::catalog::price_types::domain::entity::PriceType;

use crate::support::fakes::FakePriceTypeRepository;

#[tokio::test]
async fn updates_existing_price_type() {
    let price_type = PriceType::create("Retail", Some("Old")).expect("price type");
    let id = price_type.id();
    let repository = FakePriceTypeRepository::with(vec![price_type]);
    let use_case = UpdatePriceTypeUseCase::new(repository);

    let response = use_case
        .execute(
            id,
            UpdatePriceTypeRequest {
                name: Some("Wholesale".to_owned()),
                description: Some("New".to_owned()),
                active: Some(false),
            },
        )
        .await
        .expect("updated");

    assert_eq!(response.id, id);
    assert_eq!(response.name, "Wholesale");
    assert!(!response.active);
}

#[tokio::test]
async fn returns_not_found_for_missing_price_type() {
    let use_case = UpdatePriceTypeUseCase::new(FakePriceTypeRepository::new());
    let id = uuid::Uuid::new_v4();

    let error = use_case
        .execute(
            id,
            UpdatePriceTypeRequest {
                name: Some("Name".to_owned()),
                description: None,
                active: None,
            },
        )
        .await
        .expect_err("missing");

    assert_eq!(error, PriceTypeError::NotFound(id));
}

#[tokio::test]
async fn rejects_duplicate_name_on_update() {
    let target = PriceType::create("Target", None).expect("price type");
    let other = PriceType::create("Taken", None).expect("price type");
    let id = target.id();
    let repository = FakePriceTypeRepository::with(vec![target, other]);
    let use_case = UpdatePriceTypeUseCase::new(repository);

    let error = use_case
        .execute(
            id,
            UpdatePriceTypeRequest {
                name: Some("Taken".to_owned()),
                description: None,
                active: None,
            },
        )
        .await
        .expect_err("duplicate");

    assert_eq!(error, PriceTypeError::DuplicateName("Taken".to_owned()));
}
