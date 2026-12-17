use app::features::analytics::dashboard::application::dto::response::dashboard_summary_response::DashboardSummaryResponse;
use app::features::analytics::dashboard::application::dto::response::invoice_due_response::InvoiceDueResponse;
use app::features::analytics::dashboard::application::dto::response::monthly_sales_response::MonthlySalesResponse;
use app::features::analytics::dashboard::application::dto::response::profit_summary_response::ProfitSummaryResponse;
use app::features::analytics::dashboard::application::dto::response::purchase_due_response::PurchaseDueResponse;
use app::features::analytics::dashboard::application::dto::response::top_item_response::TopItemResponse;
use app::features::analytics::dashboard::application::ports::out::dashboard_query_gateway::DashboardQueryGateway;
use app::features::analytics::dashboard::application::summary::use_case::get_dashboard_use_case as use_case;
use uuid::Uuid;

struct FakeGateway {
    last_period: std::cell::RefCell<String>,
    last_limit: std::cell::RefCell<i64>,
    last_scope: std::cell::RefCell<String>,
}

impl FakeGateway {
    fn new() -> Self {
        Self {
            last_period: std::cell::RefCell::new(String::new()),
            last_limit: std::cell::RefCell::new(0),
            last_scope: std::cell::RefCell::new(String::new()),
        }
    }
}

impl DashboardQueryGateway for FakeGateway {
    async fn get_summary(&self) -> laravel::Result<DashboardSummaryResponse> {
        Ok(DashboardSummaryResponse {
            monthly_sales: 100.0,
            monthly_expenses: 40.0,
            monthly_profit: 60.0,
            pending_orders: 2,
            pending_invoices: 3,
            overdue_invoices: 1,
            overdue_receivables: 25.0,
            low_stock_products: 4,
        })
    }
    async fn get_monthly_sales(&self) -> laravel::Result<Vec<MonthlySalesResponse>> {
        Ok(vec![MonthlySalesResponse {
            month: "2026-12".into(),
            total: 100.0,
        }])
    }
    async fn get_sales_trend(&self, period: &str) -> laravel::Result<Vec<MonthlySalesResponse>> {
        *self.last_period.borrow_mut() = period.to_owned();
        Ok(vec![MonthlySalesResponse {
            month: period.into(),
            total: 50.0,
        }])
    }
    async fn get_profit_summary(&self, period: &str) -> laravel::Result<ProfitSummaryResponse> {
        *self.last_period.borrow_mut() = period.to_owned();
        Ok(ProfitSummaryResponse {
            billing: 100.0,
            expenses: 30.0,
            net: 70.0,
        })
    }
    async fn get_top_products(&self, limit: i64) -> laravel::Result<Vec<TopItemResponse>> {
        *self.last_limit.borrow_mut() = limit;
        Ok(vec![TopItemResponse {
            id: Uuid::new_v4().to_string(),
            name: "Product".into(),
            total: 25.0,
        }])
    }
    async fn get_top_customers(&self, limit: i64) -> laravel::Result<Vec<TopItemResponse>> {
        *self.last_limit.borrow_mut() = limit;
        Ok(vec![TopItemResponse {
            id: Uuid::new_v4().to_string(),
            name: "Customer".into(),
            total: 75.0,
        }])
    }
    async fn get_recent_activity(&self) -> laravel::Result<Vec<serde_json::Value>> {
        Ok(vec![serde_json::json!({ "type": "invoice" })])
    }
    async fn get_invoice_due_schedule(&self, scope: &str) -> laravel::Result<Vec<InvoiceDueResponse>> {
        *self.last_scope.borrow_mut() = scope.to_owned();
        Ok(vec![InvoiceDueResponse {
            invoice_id: Uuid::new_v4(),
            invoice_number: "INV-1".into(),
            customer_id: Uuid::new_v4(),
            customer_name: "Customer".into(),
            due_date: "2026-12-31".into(),
            amount: 100.0,
        }])
    }
    async fn get_purchase_due_schedule(&self, scope: &str) -> laravel::Result<Vec<PurchaseDueResponse>> {
        *self.last_scope.borrow_mut() = scope.to_owned();
        Ok(vec![PurchaseDueResponse {
            purchase_id: Uuid::new_v4(),
            purchase_number: "PUR-1".into(),
            supplier_id: Uuid::new_v4(),
            supplier_name: "Supplier".into(),
            due_date: "2026-12-31".into(),
            amount: 80.0,
        }])
    }
}

#[tokio::test]
async fn delegates_summary_and_sales_queries_to_gateway() {
    let gateway = FakeGateway::new();
    let summary = use_case::get_summary(&gateway).await.unwrap();
    assert_eq!(summary.monthly_profit, 60.0);
    assert_eq!(use_case::get_monthly_sales(&gateway).await.unwrap().len(), 1);
    let trend = use_case::get_sales_trend(&gateway, "WEEK").await.unwrap();
    assert_eq!(trend[0].month, "WEEK");
    assert_eq!(*gateway.last_period.borrow(), "WEEK");
}

#[tokio::test]
async fn delegates_profit_tops_activity_and_due_schedules() {
    let gateway = FakeGateway::new();
    assert_eq!(use_case::get_profit_summary(&gateway, "YEAR").await.unwrap().net, 70.0);
    assert_eq!(use_case::get_top_products(&gateway, 3).await.unwrap().len(), 1);
    assert_eq!(*gateway.last_limit.borrow(), 3);
    assert_eq!(
        use_case::get_top_customers(&gateway, 8).await.unwrap()[0].name,
        "Customer"
    );
    assert_eq!(*gateway.last_limit.borrow(), 8);
    assert_eq!(use_case::get_recent_activity(&gateway).await.unwrap().len(), 1);
    assert_eq!(
        use_case::get_invoice_due_schedule(&gateway, "OVERDUE")
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(*gateway.last_scope.borrow(), "OVERDUE");
    assert_eq!(
        use_case::get_purchase_due_schedule(&gateway, "UPCOMING")
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(*gateway.last_scope.borrow(), "UPCOMING");
}
