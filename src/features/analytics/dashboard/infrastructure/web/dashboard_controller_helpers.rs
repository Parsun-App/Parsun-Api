pub use crate::features::analytics::dashboard::application::dto::query::dashboard_queries::{
    LimitQuery, PeriodQuery, ScopeQuery,
};
use crate::features::analytics::dashboard::application::dto::response::dashboard_summary_response::DashboardSummaryResponse;
use crate::features::analytics::dashboard::application::dto::response::invoice_due_response::InvoiceDueResponse;
use crate::features::analytics::dashboard::application::dto::response::monthly_sales_response::MonthlySalesResponse;
use crate::features::analytics::dashboard::application::dto::response::profit_summary_response::ProfitSummaryResponse;
use crate::features::analytics::dashboard::application::dto::response::purchase_due_response::PurchaseDueResponse;
use crate::features::analytics::dashboard::application::dto::response::top_item_response::TopItemResponse;
use crate::features::analytics::dashboard::application::summary::use_case::get_dashboard_use_case;
use crate::features::analytics::dashboard::infrastructure::persistence::queries::postgres_dashboard_query_adapter::PostgresDashboardQueryAdapter;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;
use serde_json::Value;

pub(crate) fn gateway() -> PostgresDashboardQueryAdapter {
    PostgresDashboardQueryAdapter::new()
}
