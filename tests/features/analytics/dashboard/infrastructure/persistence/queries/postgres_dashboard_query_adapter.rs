use app::features::analytics::dashboard::application::ports::out::dashboard_query_gateway::DashboardQueryGateway;
use app::features::analytics::dashboard::infrastructure::persistence::queries::postgres_dashboard_query_adapter::PostgresDashboardQueryAdapter;
use laravel::testing::prelude::*;

#[laravel::test]
async fn computes_summary_and_due_schedules_without_failing(_app: Application) {
    let adapter = PostgresDashboardQueryAdapter::new();
    let summary = adapter.get_summary().await.expect("summary");
    assert!(summary.monthly_sales >= 0.0);
    assert!(summary.monthly_collected >= 0.0);
    assert!(summary.monthly_expenses >= 0.0);
    assert!(
        (summary.monthly_profit - (summary.monthly_collected - summary.monthly_expenses)).abs() < 0.001
    );
    assert!(summary.pending_invoices >= 0);
    assert!(summary.overdue_invoices >= 0);
    assert!(summary.low_stock_products >= 0);

    assert_eq!(adapter.get_monthly_sales().await.unwrap().len(), 12);
    assert_eq!(adapter.get_sales_trend("DAY").await.unwrap().len(), 7);
    assert_eq!(adapter.get_sales_trend("WEEK").await.unwrap().len(), 4);
    assert!(adapter.get_sales_trend("YEAR").await.unwrap().len() >= 2);
    assert!(adapter.get_sales_trend("unknown").await.unwrap().len() == 12);

    let profit = adapter.get_profit_summary("MONTH").await.unwrap();
    assert!((profit.net - (profit.billing - profit.expenses)).abs() < 0.001);

    assert!(adapter.get_top_products(5).await.unwrap().len() <= 5);
    assert!(adapter.get_top_customers(5).await.unwrap().len() <= 5);
    assert!(adapter.get_recent_activity().await.unwrap().len() <= 10);
    assert!(adapter.get_invoice_due_schedule("ALL").await.unwrap().len() <= 10);
    assert!(adapter.get_invoice_due_schedule("OVERDUE").await.unwrap().len() <= 10);
    assert!(adapter.get_invoice_due_schedule("UPCOMING").await.unwrap().len() <= 10);
    assert!(adapter.get_purchase_due_schedule("ALL").await.unwrap().len() <= 10);
}
