use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use super::invoice_controller_helpers::*;
use crate::features::sales::invoices::application::cancel::request::cancel_invoice_request::CancelInvoiceRequest;
use crate::features::sales::invoices::application::cancel::use_case::cancel_invoice_use_case::CancelInvoiceUseCase;
use crate::features::sales::invoices::application::confirm::request::confirm_invoice_request::ConfirmInvoiceRequest;
use crate::features::sales::invoices::application::confirm::use_case::confirm_invoice_use_case::ConfirmInvoiceUseCase;
use crate::features::sales::invoices::application::create::request::create_invoice_request::CreateInvoiceRequest;
use crate::features::sales::invoices::application::create::use_case::create_invoice_use_case::CreateInvoiceUseCase;
use crate::features::sales::invoices::application::delete::use_case::delete_invoice_use_case::DeleteInvoiceUseCase;
pub use crate::features::sales::invoices::application::dto::query::invoice_query::ListInvoicesQuery;
use crate::features::sales::invoices::application::dto::response::invoice_detail_response::InvoiceDetailResponse;
use crate::features::sales::invoices::application::dto::response::invoice_list_response::InvoiceListResponse;
use crate::features::sales::invoices::application::duplicate::request::duplicate_invoice_request::DuplicateInvoiceRequest;
use crate::features::sales::invoices::application::duplicate::use_case::duplicate_invoice_use_case::DuplicateInvoiceUseCase;
use crate::features::sales::invoices::application::get::use_case::get_invoice_by_id_use_case::GetInvoiceByIdUseCase;
use crate::features::sales::invoices::application::list::use_case::get_invoices_use_case::GetInvoicesUseCase;
use crate::features::sales::invoices::application::update::request::update_invoice_request::UpdateInvoiceRequest;
use crate::features::sales::invoices::application::update::use_case::update_invoice_use_case::UpdateInvoiceUseCase;
use crate::features::sales::invoices::domain::exceptions::InvoiceError;
use crate::features::sales::invoices::infrastructure::persistence::adapters::invoice_repository_adapter::InvoiceRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreateInvoiceRequest>,
) -> laravel::Result<Created<InvoiceDetailResponse>> {
    let use_case = CreateInvoiceUseCase::new(repository());
    let response = use_case.execute(request, user.id).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListInvoicesQuery>,
) -> laravel::Result<Json<PageResponse<InvoiceListResponse>>> {
    let use_case = GetInvoicesUseCase::new(repository());
    let response = use_case
        .execute_page(
            query.from_date,
            query.to_date,
            query.customer_id,
            query.status,
            query.search,
            query.return_status,
            query.due_status,
            query.payment_type,
            query.product_id,
            query.category_id,
            query.page.unwrap_or(0),
            query.size.unwrap_or(10),
            query.order_by,
            query.order_dir,
            query.action,
        )
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<InvoiceDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = GetInvoiceByIdUseCase::new(repository());
    Ok(Json(use_case.execute(id).await.map_err(to_http)?))
}

pub async fn cancel(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<CancelInvoiceRequest>,
) -> laravel::Result<Json<InvoiceDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = CancelInvoiceUseCase::new(repository());
    Ok(Json(use_case.execute(id, request).await.map_err(to_http)?))
}

pub async fn duplicate(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<DuplicateInvoiceRequest>,
) -> laravel::Result<Created<InvoiceDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = DuplicateInvoiceUseCase::new(repository());
    let response = use_case.execute(id, request.customer_id).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn update(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdateInvoiceRequest>,
) -> laravel::Result<Json<InvoiceDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = UpdateInvoiceUseCase::new(repository());
    Ok(Json(use_case.execute(id, request).await.map_err(to_http)?))
}

pub async fn confirm(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<ConfirmInvoiceRequest>,
) -> laravel::Result<Json<InvoiceDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = ConfirmInvoiceUseCase::new(repository());
    Ok(Json(use_case.execute(id, request, user.id).await.map_err(to_http)?))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeleteInvoiceUseCase::new(repository());
    use_case.execute(id).await.map_err(to_http)?;
    Ok(NoContent)
}

pub fn protected_routes(route: &mut Router) {
    route.post("/invoices", create);
    route.get("/invoices", list);
    route.get("/invoices/{id}", get);
    route.put("/invoices/{id}/cancel", cancel);
    route.post("/invoices/{id}/duplicate", duplicate);
    route.put("/invoices/{id}", update);
    route.put("/invoices/{id}/confirm", confirm);
    route.delete("/invoices/{id}", delete);
}
