use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::procurement::purchases::infrastructure::config::purchase_config;
use crate::features::procurement::purchases::returns::application::create::request::create_purchase_return_request::CreatePurchaseReturnRequest;
use crate::features::procurement::purchases::returns::application::create::use_case::create_purchase_return_use_case::CreatePurchaseReturnUseCase;
use crate::features::procurement::purchases::returns::application::delete::use_case::delete_purchase_return_use_case::DeletePurchaseReturnUseCase;
use crate::features::procurement::purchases::returns::application::dto::request::list_purchase_returns_query::ListPurchaseReturnsQuery;
use crate::features::procurement::purchases::returns::application::dto::response::purchase_return_list_response::PurchaseReturnListResponse;
use crate::features::procurement::purchases::returns::application::dto::response::purchase_return_response::PurchaseReturnResponse;
use crate::features::procurement::purchases::returns::application::get::use_case::get_purchase_return_by_id_use_case::GetPurchaseReturnByIdUseCase;
use crate::features::procurement::purchases::returns::application::list::use_case::list_purchase_returns_use_case::ListPurchaseReturnsUseCase;
use crate::features::procurement::purchases::returns::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;
use crate::features::procurement::purchases::returns::infrastructure::config::purchase_return_config;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

fn to_http(error: PurchaseReturnError) -> laravel::Error {
    let status = match &error {
        PurchaseReturnError::NotFound(_) | PurchaseReturnError::PurchaseNotFound(_) => 404,
        PurchaseReturnError::Validation(_) => 400,
        PurchaseReturnError::InvalidState(_) => 409,
        PurchaseReturnError::Infrastructure(_) => 500,
    };
    laravel::Error::new(status, error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        laravel::Error::new(
            400,
            PurchaseReturnError::Validation(format!("Invalid purchase return id: {raw}")),
        )
    })
}

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreatePurchaseReturnRequest>,
) -> laravel::Result<Created<PurchaseReturnResponse>> {
    let use_case = CreatePurchaseReturnUseCase::new(
        purchase_return_config::repository(),
        purchase_config::repository(),
        purchase_return_config::response_assembler(),
        purchase_return_config::inventory_gateway(),
    );
    let response = use_case
        .execute(request, user.id, "User")
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list(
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

pub async fn get(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<PurchaseReturnResponse>> {
    let id = parse_id(id)?;
    let use_case = GetPurchaseReturnByIdUseCase::new(
        purchase_return_config::repository(),
        purchase_return_config::response_assembler(),
    );
    let response = use_case.execute(id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn delete(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeletePurchaseReturnUseCase::new(
        purchase_return_config::repository(),
        purchase_config::repository(),
        purchase_return_config::inventory_gateway(),
    );
    use_case
        .execute(id, user.id, "User")
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}
