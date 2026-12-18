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

fn to_http(error: PurchaseError) -> laravel::Error {
    let status = match &error {
        PurchaseError::NotFound(_) => 404,
        PurchaseError::Validation(_) => 400,
        PurchaseError::InvalidState(_) => 409,
        PurchaseError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            PurchaseError::Validation(format!("Invalid purchase id: {raw}")),
        )
    })
}

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreatePurchaseRequest>,
) -> laravel::Result<Created<PurchaseDetailResponse>> {
    let use_case = CreatePurchaseUseCase::new(
        purchase_config::repository(),
        purchase_config::supplier_gateway(),
        purchase_config::product_gateway(),
        purchase_config::actor_gateway(),
        purchase_config::detail_response_assembler(),
    );
    let response = use_case.execute(request, user.id).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListPurchasesQuery>,
) -> laravel::Result<Json<PageResponse<PurchaseListResponse>>> {
    let use_case = ListPurchasesUseCase::new(purchase_config::repository());
    let page = query.page.unwrap_or(0);
    let size = query.size.unwrap_or(10);
    let order_by = query.order_by.unwrap_or_else(|| "createdAt".to_owned());
    let order_dir = query.order_dir.unwrap_or_else(|| "desc".to_owned());
    let response = use_case
        .execute_page(
            query.from_date,
            query.to_date,
            query.supplier_id,
            query.status,
            query.product_id,
            query.category_id,
            query.search,
            page,
            size,
            order_by,
            order_dir,
            query.action,
        )
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn products(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<GetProductsForPurchaseQuery>,
) -> laravel::Result<Json<PageResponse<PurchaseProductResponse>>> {
    let use_case = GetProductsForPurchaseUseCase::new(
        purchase_config::product_catalog_gateway(),
        purchase_config::warehouse_gateway(),
    );
    let page = query.page.unwrap_or(0);
    let size = query.size.unwrap_or(10);
    let response = use_case
        .execute(query.search, query.category_id, page, size)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<PurchaseDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = GetPurchaseByIdUseCase::new(
        purchase_config::repository(),
        purchase_config::warehouse_gateway(),
        purchase_return_config::repository(),
    );
    let response = use_case.execute(id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn update(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdatePurchaseRequest>,
) -> laravel::Result<Json<PurchaseDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = UpdatePurchaseUseCase::new(
        purchase_config::repository(),
        purchase_config::product_gateway(),
        purchase_config::supplier_gateway(),
        purchase_config::detail_response_assembler(),
    );
    let response = use_case.execute(id, request).await.map_err(to_http)?;
    Ok(Json(response))
}

async fn advance_fulfillment(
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

pub async fn fabricate(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<PurchaseDetailResponse>> {
    let id = parse_id(id)?;
    let response = advance_fulfillment(id, PurchaseFulfillmentStage::Manufacturing, user.id).await?;
    Ok(Json(response))
}

pub async fn send(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<PurchaseDetailResponse>> {
    let id = parse_id(id)?;
    let response = advance_fulfillment(id, PurchaseFulfillmentStage::Sent, user.id).await?;
    Ok(Json(response))
}

pub async fn receive(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<PurchaseDetailResponse>> {
    let id = parse_id(id)?;
    let response = advance_fulfillment(id, PurchaseFulfillmentStage::Receiving, user.id).await?;
    Ok(Json(response))
}

pub async fn confirm(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<ConfirmPurchaseRequest>,
) -> laravel::Result<Json<PurchaseDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = ConfirmPurchaseUseCase::new(
        purchase_config::repository(),
        purchase_config::inventory_gateway(),
        purchase_config::detail_response_assembler(),
        purchase_config::supplier_credit_gateway(),
        purchase_config::actor_gateway(),
        purchase_return_config::repository(),
    );
    let response = use_case
        .execute(id, request.confirmation_password, Some(user.id))
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn cancel(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<CancelPurchaseRequest>,
) -> laravel::Result<Json<PurchaseDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = CancelPurchaseUseCase::new(
        purchase_config::repository(),
        purchase_config::inventory_gateway(),
        purchase_config::detail_response_assembler(),
    );
    let response = use_case.execute(id, request).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeletePurchaseUseCase::new(purchase_config::repository());
    use_case.execute(id).await.map_err(to_http)?;
    Ok(NoContent)
}
