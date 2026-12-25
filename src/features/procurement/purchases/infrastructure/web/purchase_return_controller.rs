use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use super::purchase_return_controller_helpers::*;
use crate::features::procurement::purchases::application::returns::cancel::request::cancel_purchase_return_request::CancelPurchaseReturnRequest;
use crate::features::procurement::purchases::application::returns::cancel::use_case::cancel_purchase_return_use_case::CancelPurchaseReturnUseCase;
use crate::features::procurement::purchases::application::returns::create::request::create_purchase_return_request::CreatePurchaseReturnRequest;
use crate::features::procurement::purchases::application::returns::create::use_case::create_purchase_return_use_case::CreatePurchaseReturnUseCase;
use crate::features::procurement::purchases::application::returns::dto::request::list_purchase_returns_query::ListPurchaseReturnsQuery;
use crate::features::procurement::purchases::application::returns::dto::response::purchase_return_list_response::PurchaseReturnListResponse;
use crate::features::procurement::purchases::application::returns::dto::response::purchase_return_response::PurchaseReturnResponse;
use crate::features::procurement::purchases::application::returns::get::use_case::get_purchase_return_by_id_use_case::GetPurchaseReturnByIdUseCase;
use crate::features::procurement::purchases::application::returns::list::use_case::list_purchase_returns_use_case::ListPurchaseReturnsUseCase;
use crate::features::procurement::purchases::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;
use crate::features::procurement::purchases::infrastructure::config::purchase_config;
use crate::features::procurement::purchases::infrastructure::config::purchase_return_config;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Params(purchase_id): Params<String>,
    Json(request): Json<CreatePurchaseReturnRequest>,
) -> laravel::Result<Created<PurchaseReturnResponse>> {
    let purchase_id = parse_purchase_id(purchase_id)?;
    let use_case = CreatePurchaseReturnUseCase::new(
        purchase_return_config::repository(),
        purchase_config::repository(),
        purchase_return_config::response_assembler(),
        purchase_return_config::inventory_gateway(),
    );
    let response = use_case
        .execute(purchase_id, request, user.id, "User")
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(purchase_id): Params<String>,
    Query(query): Query<ListPurchaseReturnsQuery>,
) -> laravel::Result<Json<PageResponse<PurchaseReturnListResponse>>> {
    let purchase_id = parse_purchase_id(purchase_id)?;
    let use_case = ListPurchaseReturnsUseCase::new(
        purchase_return_config::repository(),
        purchase_return_config::response_assembler(),
    );
    let page = query.page.unwrap_or(0);
    let size = query.size.unwrap_or(10);
    let order_by = query.order_by.unwrap_or_else(|| "createdAt".to_owned());
    let order_dir = query.order_dir.unwrap_or_else(|| "desc".to_owned());
    let response = use_case
        .execute_page(
            query.date_from,
            query.date_to,
            query.supplier_id,
            Some(purchase_id),
            query.search,
            query.return_type,
            page,
            size,
            order_by,
            order_dir,
        )
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get(
    Authenticated(_user): Authenticated<JwtUser>,
    Params((purchase_id, id)): Params<(String, String)>,
) -> laravel::Result<Json<PurchaseReturnResponse>> {
    let purchase_id = parse_purchase_id(purchase_id)?;
    let id = parse_id(id)?;
    let use_case = GetPurchaseReturnByIdUseCase::new(
        purchase_return_config::repository(),
        purchase_return_config::response_assembler(),
    );
    let response = use_case.execute(purchase_id, id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn cancel(
    Authenticated(user): Authenticated<JwtUser>,
    Params((purchase_id, id)): Params<(String, String)>,
    Json(request): Json<CancelPurchaseReturnRequest>,
) -> laravel::Result<NoContent> {
    let purchase_id = parse_purchase_id(purchase_id)?;
    let id = parse_id(id)?;
    let use_case = CancelPurchaseReturnUseCase::new(
        purchase_return_config::repository(),
        purchase_config::repository(),
        purchase_return_config::inventory_gateway(),
    );
    use_case
        .execute(purchase_id, id, request, user.id, "User")
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}

pub async fn create_standalone(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreatePurchaseReturnRequest>,
) -> laravel::Result<Created<PurchaseReturnResponse>> {
    let purchase_id = request.purchase_id.ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            PurchaseReturnError::Validation("Purchase is required".into()),
        )
    })?;
    let use_case = CreatePurchaseReturnUseCase::new(
        purchase_return_config::repository(),
        purchase_config::repository(),
        purchase_return_config::response_assembler(),
        purchase_return_config::inventory_gateway(),
    );
    let response = use_case
        .execute(purchase_id, request, user.id, "User")
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list_global(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListPurchaseReturnsQuery>,
) -> laravel::Result<Json<PageResponse<PurchaseReturnListResponse>>> {
    let use_case = ListPurchaseReturnsUseCase::new(
        purchase_return_config::repository(),
        purchase_return_config::response_assembler(),
    );
    let page = query.page.unwrap_or(0);
    let size = query.size.unwrap_or(10);
    let order_by = query.order_by.unwrap_or_else(|| "createdAt".to_owned());
    let order_dir = query.order_dir.unwrap_or_else(|| "desc".to_owned());
    let response = use_case
        .execute_page(
            query.date_from,
            query.date_to,
            query.supplier_id,
            query.purchase_id,
            query.search,
            query.return_type,
            page,
            size,
            order_by,
            order_dir,
        )
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_global(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<PurchaseReturnResponse>> {
    let id = parse_id(id)?;
    let use_case = GetPurchaseReturnByIdUseCase::new(
        purchase_return_config::repository(),
        purchase_return_config::response_assembler(),
    );
    Ok(Json(use_case.execute_global(id).await.map_err(to_http)?))
}

pub async fn cancel_global(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<CancelPurchaseReturnRequest>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = CancelPurchaseReturnUseCase::new(
        purchase_return_config::repository(),
        purchase_config::repository(),
        purchase_return_config::inventory_gateway(),
    );
    use_case
        .execute_global(id, request, user.id, "User")
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}
