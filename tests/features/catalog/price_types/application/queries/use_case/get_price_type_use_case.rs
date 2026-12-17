use app::features::catalog::price_types::application::exceptions::PriceTypeError;
use app::features::catalog::price_types::application::queries::use_case::GetPriceTypeUseCase;
use app::features::catalog::price_types::domain::entity::PriceType;

use crate::support::fakes::FakePriceTypeRepository;

#[tokio::test]
async fn returns_price_type_detail() {
    let price_type = PriceType::create("Retail", Some("Desc")).expect("price type");
    let id = price_type.id();
    let repository = FakePriceTypeRepository::with(vec![price_type]);
    let use_case = GetPriceTypeUseCase::new(repository);

    let response = use_case.execute(id).await.expect("found");

    assert_eq!(response.id, id);
    assert_eq!(response.name, "Retail");
    assert!(response.deletable);
}

#[tokio::test]
async fn marks_price_type_not_deletable_when_in_use() {
    let price_type = PriceType::create("Retail", None).expect("price type");
    let id = price_type.id();
    let repository = FakePriceTypeRepository::with(vec![price_type]).with_in_use(true);
    let use_case = GetPriceTypeUseCase::new(repository);

    let response = use_case.execute(id).await.expect("found");

    assert!(!response.deletable);
}

#[tokio::test]
async fn returns_not_found_for_missing_price_type() {
    let use_case = GetPriceTypeUseCase::new(FakePriceTypeRepository::new());
    let id = uuid::Uuid::new_v4();

    let error = use_case.execute(id).await.expect_err("missing");

    assert_eq!(error, PriceTypeError::NotFound(id));
}
