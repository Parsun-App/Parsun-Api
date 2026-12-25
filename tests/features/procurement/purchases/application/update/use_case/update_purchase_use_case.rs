use app::features::procurement::purchases::{
    application::update::{
        request::update_purchase_request::UpdatePurchaseRequest,
        use_case::update_purchase_use_case::UpdatePurchaseUseCase,
    },
    domain::exceptions::PurchaseError,
    infrastructure::config::purchase_config,
};
use laravel::testing::prelude::*;
use uuid::Uuid;

#[laravel::test]
async fn returns_not_found_for_missing_purchase(_app: Application) {
    let use_case = UpdatePurchaseUseCase::new(
        purchase_config::repository(),
        purchase_config::product_gateway(),
        purchase_config::supplier_gateway(),
        purchase_config::detail_response_assembler(),
    );
    let error = use_case
        .execute(
            Uuid::new_v4(),
            UpdatePurchaseRequest {
                warehouse_id: None,
                notes: Some("x".into()),
                payment_type: None,
                issue_date: None,
                due_date: None,
                lines: None,
            },
        )
        .await
        .expect_err("missing");
    assert!(matches!(error, PurchaseError::NotFound(_)));
}
