use crate::features::analytics::dashboard::application::dto::response::dashboard_summary_response::DashboardSummaryResponse;
use crate::features::analytics::dashboard::application::dto::response::invoice_due_response::InvoiceDueResponse;
use crate::features::analytics::dashboard::application::dto::response::monthly_sales_response::MonthlySalesResponse;
use crate::features::analytics::dashboard::application::dto::response::profit_summary_response::ProfitSummaryResponse;
use crate::features::analytics::dashboard::application::dto::response::purchase_due_response::PurchaseDueResponse;
use crate::features::analytics::dashboard::application::dto::response::top_item_response::TopItemResponse;

#[allow(async_fn_in_trait)]
pub trait DashboardQueryGateway {
    async fn get_summary(&self) -> laravel::Result<DashboardSummaryResponse>;
    async fn get_monthly_sales(&self) -> laravel::Result<Vec<MonthlySalesResponse>>;
    async fn get_sales_trend(&self, period: &str) -> laravel::Result<Vec<MonthlySalesResponse>>;
    async fn get_profit_summary(&self, period: &str) -> laravel::Result<ProfitSummaryResponse>;
    async fn get_top_products(&self, limit: i64) -> laravel::Result<Vec<TopItemResponse>>;
    async fn get_top_customers(&self, limit: i64) -> laravel::Result<Vec<TopItemResponse>>;
    async fn get_recent_activity(&self) -> laravel::Result<Vec<serde_json::Value>>;
    async fn get_invoice_due_schedule(&self, scope: &str) -> laravel::Result<Vec<InvoiceDueResponse>>;
    async fn get_purchase_due_schedule(&self, scope: &str) -> laravel::Result<Vec<PurchaseDueResponse>>;
}
