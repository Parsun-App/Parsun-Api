use app::features::catalog::price_types::application::delete::use_case::DeletePriceTypeUseCase;
use app::features::catalog::price_types::application::exceptions::PriceTypeError;
use app::features::catalog::price_types::domain::entity::PriceType;

use crate::support::fakes::FakePriceTypeRepository;

#[tokio::test]
async fn deletes_unused_price_type() {
    let price_type = PriceType::create("Retail", None).expect("price type");
    let id = price_type.id();
    let repository = FakePriceTypeRepository::with(vec![price_type]);
    let use_case = DeletePriceTypeUseCase::new(repository.clone());

    use_case.execute(id).await.expect("deleted");

    assert_eq!(repository.deleted(), vec![id]);
    assert!(repository.stored().is_empty());
}

#[tokio::test]
async fn rejects_price_type_in_use() {
    let price_type = PriceType::create("Retail", None).expect("price type");
    let id = price_type.id();
    let repository = FakePriceTypeRepository::with(vec![price_type]).with_in_use(true);
    let use_case = DeletePriceTypeUseCase::new(repository.clone());

    let error = use_case.execute(id).await.expect_err("in use");

    assert_eq!(error, PriceTypeError::InUse(id));
}

#[tokio::test]
async fn returns_not_found_for_missing_price_type() {
    let use_case = DeletePriceTypeUseCase::new(FakePriceTypeRepository::new());
    let id = uuid::Uuid::new_v4();

    let error = use_case.execute(id).await.expect_err("missing");

    assert_eq!(error, PriceTypeError::NotFound(id));
}
