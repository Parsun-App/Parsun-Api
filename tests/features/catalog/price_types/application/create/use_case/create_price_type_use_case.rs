use app::features::catalog::price_types::application::create::request::CreatePriceTypeRequest;
use app::features::catalog::price_types::application::create::use_case::CreatePriceTypeUseCase;
use app::features::catalog::price_types::application::exceptions::PriceTypeError;
use app::features::catalog::price_types::domain::entity::PriceType;

use crate::support::fakes::FakePriceTypeRepository;

#[tokio::test]
async fn creates_price_type_when_name_is_available() {
    let use_case = CreatePriceTypeUseCase::new(FakePriceTypeRepository::new());

    let response = use_case
        .execute(CreatePriceTypeRequest {
            name: Some("  Wholesale  ".to_owned()),
            description: Some("Bulk".to_owned()),
        })
        .await
        .expect("created");

    assert_eq!(response.name, "Wholesale");
    assert_eq!(response.description.as_deref(), Some("Bulk"));
    assert!(response.active);
}

#[tokio::test]
async fn rejects_duplicate_price_type_name() {
    let existing = PriceType::create("Retail", None).expect("price type");
    let use_case = CreatePriceTypeUseCase::new(FakePriceTypeRepository::with(vec![existing]));

    let error = use_case
        .execute(CreatePriceTypeRequest {
            name: Some("retail".to_owned()),
            description: None,
        })
        .await
        .expect_err("duplicate");

    assert!(matches!(error, PriceTypeError::DuplicateName(name) if name == "retail"));
}

#[tokio::test]
async fn rejects_blank_price_type_name() {
    let use_case = CreatePriceTypeUseCase::new(FakePriceTypeRepository::new());

    let error = use_case
        .execute(CreatePriceTypeRequest {
            name: Some("  ".to_owned()),
            description: None,
        })
        .await
        .expect_err("blank");

    assert!(matches!(error, PriceTypeError::Validation(_)));
}
