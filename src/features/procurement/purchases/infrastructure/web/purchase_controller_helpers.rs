use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;
use crate::features::procurement::purchases::application::cancel::request::cancel_purchase_request::CancelPurchaseRequest;
use crate::features::procurement::purchases::application::cancel::use_case::cancel_purchase_use_case::CancelPurchaseUseCase;
use crate::features::procurement::purchases::application::confirm::request::confirm_purchase_request::ConfirmPurchaseRequest;
use crate::features::procurement::purchases::application::confirm::use_case::confirm_purchase_use_case::ConfirmPurchaseUseCase;
use crate::features::procurement::purchases::application::create::request::create_purchase_request::CreatePurchaseRequest;
use crate::features::procurement::purchases::application::create::use_case::create_purchase_use_case::CreatePurchaseUseCase;
use crate::features::procurement::purchases::application::delete::use_case::delete_purchase_use_case::DeletePurchaseUseCase;
use crate::features::procurement::purchases::application::dto::request::get_products_for_purchase_query::GetProductsForPurchaseQuery;
use crate::features::procurement::purchases::application::dto::request::list_purchases_query::ListPurchasesQuery;
use crate::features::procurement::purchases::application::dto::response::purchase_detail_response::PurchaseDetailResponse;
use crate::features::procurement::purchases::application::dto::response::purchase_list_response::PurchaseListResponse;
use crate::features::procurement::purchases::application::dto::response::purchase_product_response::PurchaseProductResponse;
use crate::features::procurement::purchases::application::fulfillment::model::purchase_fulfillment_stage::PurchaseFulfillmentStage;
use crate::features::procurement::purchases::application::fulfillment::use_case::advance_purchase_fulfillment_use_case::AdvancePurchaseFulfillmentUseCase;
use crate::features::procurement::purchases::application::get::use_case::get_purchase_by_id_use_case::GetPurchaseByIdUseCase;
use crate::features::procurement::purchases::application::list::use_case::list_purchases_use_case::ListPurchasesUseCase;
use crate::features::procurement::purchases::application::products::use_case::get_products_for_purchase_use_case::GetProductsForPurchaseUseCase;
use crate::features::procurement::purchases::application::update::request::update_purchase_request::UpdatePurchaseRequest;
use crate::features::procurement::purchases::application::update::use_case::update_purchase_use_case::UpdatePurchaseUseCase;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::infrastructure::config::purchase_config;
use crate::features::procurement::purchases::infrastructure::config::purchase_return_config;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub(crate) fn to_http(error: PurchaseError) -> laravel::Error {
    let status = match &error {
        PurchaseError::NotFound(_) => 404,
        PurchaseError::Validation(_) => 400,
        PurchaseError::InvalidState(_) => 409,
        PurchaseError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            PurchaseError::Validation(format!("Invalid purchase id: {raw}")),
        )
    })
}

pub(crate) async fn advance_fulfillment(
    id: Uuid,
    stage: PurchaseFulfillmentStage,
    user_id: Uuid,
) -> laravel::Result<PurchaseDetailResponse> {
    let use_case = AdvancePurchaseFulfillmentUseCase::new(
        purchase_config::repository(),
        purchase_config::detail_response_assembler(),
    );
    use_case.execute(id, stage, Some(user_id)).await.map_err(to_http)
}
