use app::features::procurement::purchases::{
    application::get::use_case::get_purchase_by_id_use_case::GetPurchaseByIdUseCase, domain::exceptions::PurchaseError,
    infrastructure::config::purchase_config, returns::infrastructure::config::purchase_return_config,
};
use laravel::testing::prelude::*;
use uuid::Uuid;

#[laravel::test]
async fn returns_not_found_for_missing_purchase(_app: Application) {
    let use_case = GetPurchaseByIdUseCase::new(
        purchase_config::repository(),
        purchase_config::warehouse_gateway(),
        purchase_return_config::repository(),
    );
    let error = use_case.execute(Uuid::new_v4()).await.expect_err("missing");
    assert!(matches!(error, PurchaseError::NotFound(_)));
}
