use crate::features::analytics::dashboard::application::dto::response::dashboard_summary_response::DashboardSummaryResponse;
use crate::features::analytics::dashboard::application::dto::response::invoice_due_response::InvoiceDueResponse;
use crate::features::analytics::dashboard::application::dto::response::monthly_sales_response::MonthlySalesResponse;
use crate::features::analytics::dashboard::application::dto::response::profit_summary_response::ProfitSummaryResponse;
use crate::features::analytics::dashboard::application::dto::response::purchase_due_response::PurchaseDueResponse;
use crate::features::analytics::dashboard::application::dto::response::top_item_response::TopItemResponse;
use crate::features::analytics::dashboard::application::ports::out::dashboard_query_gateway::DashboardQueryGateway;

pub async fn get_summary<G: DashboardQueryGateway>(gateway: &G) -> laravel::Result<DashboardSummaryResponse> {
    gateway.get_summary().await
}

pub async fn get_monthly_sales<G: DashboardQueryGateway>(gateway: &G) -> laravel::Result<Vec<MonthlySalesResponse>> {
    gateway.get_monthly_sales().await
}

pub async fn get_sales_trend<G: DashboardQueryGateway>(
    gateway: &G,
    period: &str,
) -> laravel::Result<Vec<MonthlySalesResponse>> {
    gateway.get_sales_trend(period).await
}

pub async fn get_profit_summary<G: DashboardQueryGateway>(
    gateway: &G,
    period: &str,
) -> laravel::Result<ProfitSummaryResponse> {
    gateway.get_profit_summary(period).await
}

pub async fn get_top_products<G: DashboardQueryGateway>(
    gateway: &G,
    limit: i64,
) -> laravel::Result<Vec<TopItemResponse>> {
    gateway.get_top_products(limit).await
}

pub async fn get_top_customers<G: DashboardQueryGateway>(
    gateway: &G,
    limit: i64,
) -> laravel::Result<Vec<TopItemResponse>> {
    gateway.get_top_customers(limit).await
}

pub async fn get_recent_activity<G: DashboardQueryGateway>(gateway: &G) -> laravel::Result<Vec<serde_json::Value>> {
    gateway.get_recent_activity().await
}

pub async fn get_invoice_due_schedule<G: DashboardQueryGateway>(
    gateway: &G,
    scope: &str,
) -> laravel::Result<Vec<InvoiceDueResponse>> {
    gateway.get_invoice_due_schedule(scope).await
}

pub async fn get_purchase_due_schedule<G: DashboardQueryGateway>(
    gateway: &G,
    scope: &str,
) -> laravel::Result<Vec<PurchaseDueResponse>> {
    gateway.get_purchase_due_schedule(scope).await
}
