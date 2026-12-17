use app::features::partners::customers::credit::application::dto::response::credit_status_response::CreditStatusResponse;
use app::features::partners::customers::credit::application::dto::response::overdue_invoice_response::OverdueInvoiceResponse;
use app::features::partners::customers::credit::application::exceptions::credit_limit_exceeded_exception::CreditError;
use app::features::partners::customers::credit::application::overdue::use_case::get_overdue_invoices_use_case::GetOverdueInvoicesUseCase;
use app::features::partners::customers::credit::application::ports::r#out::credit_validation_gateway::CreditValidationGateway;
use serde_json::json;
use uuid::Uuid;

struct FakeGateway {
    overdue: Vec<OverdueInvoiceResponse>,
    fail: bool,
}

impl CreditValidationGateway for FakeGateway {
    async fn get_credit_status(&self, _customer_id: Uuid) -> Result<CreditStatusResponse, CreditError> {
        Err(CreditError::Infrastructure("unused".into()))
    }
    async fn find_all_overdue_invoices(&self) -> Result<Vec<OverdueInvoiceResponse>, CreditError> {
        if self.fail {
            return Err(CreditError::Infrastructure("db down".into()));
        }
        Ok(self.overdue.clone())
    }
}

#[tokio::test]
async fn delegates_overdue_invoice_lookup() {
    let use_case = GetOverdueInvoicesUseCase::new(FakeGateway {
        overdue: vec![OverdueInvoiceResponse {
            invoice_number: "INV-1".into(),
            amount: json!(50),
            due_date: "2026-01-01".into(),
            days_overdue: 10,
        }],
        fail: false,
    });
    let rows = use_case.execute().await.expect("overdue");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].invoice_number, "INV-1");
    assert_eq!(rows[0].days_overdue, 10);
}

#[tokio::test]
async fn propagates_gateway_error() {
    let use_case = GetOverdueInvoicesUseCase::new(FakeGateway {
        overdue: Vec::new(),
        fail: true,
    });
    assert!(matches!(use_case.execute().await, Err(CreditError::Infrastructure(_))));
}
