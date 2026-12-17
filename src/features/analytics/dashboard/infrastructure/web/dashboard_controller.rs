use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;
use serde_json::Value;

use crate::features::analytics::dashboard::application::dto::response::dashboard_summary_response::DashboardSummaryResponse;
use crate::features::analytics::dashboard::application::dto::response::invoice_due_response::InvoiceDueResponse;
use crate::features::analytics::dashboard::application::dto::response::monthly_sales_response::MonthlySalesResponse;
use crate::features::analytics::dashboard::application::dto::response::profit_summary_response::ProfitSummaryResponse;
use crate::features::analytics::dashboard::application::dto::response::purchase_due_response::PurchaseDueResponse;
use crate::features::analytics::dashboard::application::dto::response::top_item_response::TopItemResponse;
use crate::features::analytics::dashboard::application::summary::use_case::get_dashboard_use_case;
use crate::features::analytics::dashboard::infrastructure::persistence::queries::postgres_dashboard_query_adapter::PostgresDashboardQueryAdapter;
use crate::features::platform::auth::authorization::application::services::access_service;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
pub struct PeriodQuery {
    pub period: Option<String>,
}

#[laravel::query]
pub struct LimitQuery {
    pub limit: Option<i64>,
}

#[laravel::query]
pub struct ScopeQuery {
    pub scope: Option<String>,
}

fn gateway() -> PostgresDashboardQueryAdapter { PostgresDashboardQueryAdapter::new() }

async fn require(user_id: uuid::Uuid) -> laravel::Result<()> {
    access_service::require_permission(user_id, "DASHBOARD", "VIEW")
        .await
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(error.status(), error))?;
    Ok(())
}

pub async fn get_summary(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<DashboardSummaryResponse>> {
    require(user.id).await?;
    Ok(Json(get_dashboard_use_case::get_summary(&gateway()).await?))
}

pub async fn get_monthly_sales(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<PeriodQuery>,
) -> laravel::Result<Json<Vec<MonthlySalesResponse>>> {
    require(user.id).await?;
    Ok(Json(
        get_dashboard_use_case::get_sales_trend(
            &gateway(),
            &query.period.unwrap_or_else(|| "MONTH".into()),
        )
        .await?,
    ))
}

pub async fn get_profit_summary(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<PeriodQuery>,
) -> laravel::Result<Json<ProfitSummaryResponse>> {
    require(user.id).await?;
    Ok(Json(
        get_dashboard_use_case::get_profit_summary(
            &gateway(),
            &query.period.unwrap_or_else(|| "MONTH".into()),
        )
        .await?,
    ))
}

pub async fn get_top_products(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<LimitQuery>,
) -> laravel::Result<Json<Vec<TopItemResponse>>> {
    require(user.id).await?;
    Ok(Json(
        get_dashboard_use_case::get_top_products(&gateway(), query.limit.unwrap_or(5)).await?,
    ))
}

pub async fn get_top_customers(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<LimitQuery>,
) -> laravel::Result<Json<Vec<TopItemResponse>>> {
    require(user.id).await?;
    Ok(Json(
        get_dashboard_use_case::get_top_customers(&gateway(), query.limit.unwrap_or(5)).await?,
    ))
}

pub async fn get_recent_activity(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<Vec<Value>>> {
    require(user.id).await?;
    Ok(Json(get_dashboard_use_case::get_recent_activity(&gateway()).await?))
}

pub async fn get_invoice_due_schedule(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<ScopeQuery>,
) -> laravel::Result<Json<Vec<InvoiceDueResponse>>> {
    require(user.id).await?;
    Ok(Json(
        get_dashboard_use_case::get_invoice_due_schedule(
            &gateway(),
            &query.scope.unwrap_or_else(|| "ALL".into()),
        )
        .await?,
    ))
}

pub async fn get_purchase_due_schedule(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<ScopeQuery>,
) -> laravel::Result<Json<Vec<PurchaseDueResponse>>> {
    require(user.id).await?;
    Ok(Json(
        get_dashboard_use_case::get_purchase_due_schedule(
            &gateway(),
            &query.scope.unwrap_or_else(|| "ALL".into()),
        )
        .await?,
    ))
}
