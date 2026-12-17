use app::features::partners::customers::credit::application::dto::response::credit_status_response::CreditStatusResponse;
use app::features::partners::customers::credit::application::dto::response::overdue_invoice_response::OverdueInvoiceResponse;
use app::features::partners::customers::credit::application::exceptions::credit_limit_exceeded_exception::CreditError;
use app::features::partners::customers::credit::application::ports::r#out::credit_validation_gateway::CreditValidationGateway;
use app::features::partners::customers::credit::application::status::use_case::get_customer_credit_status_use_case::GetCustomerCreditStatusUseCase;
use serde_json::json;
use uuid::Uuid;

struct FakeGateway {
    response: Option<CreditStatusResponse>,
    fail: bool,
}

impl CreditValidationGateway for FakeGateway {
    async fn get_credit_status(&self, customer_id: Uuid) -> Result<CreditStatusResponse, CreditError> {
        if self.fail {
            return Err(CreditError::CustomerNotFound("missing".into()));
        }
        let mut response = self.response.clone().expect("response");
        response.customer_id = customer_id;
        Ok(response)
    }
    async fn find_all_overdue_invoices(&self) -> Result<Vec<OverdueInvoiceResponse>, CreditError> {
        Ok(Vec::new())
    }
}

fn response() -> CreditStatusResponse {
    CreditStatusResponse {
        customer_id: Uuid::new_v4(),
        customer_name: "Acme".into(),
        customer_rif: "J-12345678-9".into(),
        credit_limit: json!(100),
        pending_balance: json!(0),
        customer_balance: json!(0),
        available_credit: json!(100),
        overdue_invoices: Vec::new(),
        has_overdue: false,
        can_create_credit_invoice: true,
    }
}

#[tokio::test]
async fn delegates_credit_status_lookup() {
    let use_case = GetCustomerCreditStatusUseCase::new(FakeGateway {
        response: Some(response()),
        fail: false,
    });
    let customer_id = Uuid::new_v4();
    let result = use_case.execute(customer_id).await.expect("status");
    assert_eq!(result.customer_id, customer_id);
    assert!(result.can_create_credit_invoice);
}

#[tokio::test]
async fn propagates_gateway_errors() {
    let use_case = GetCustomerCreditStatusUseCase::new(FakeGateway {
        response: None,
        fail: true,
    });
    assert!(matches!(
        use_case.execute(Uuid::new_v4()).await,
        Err(CreditError::CustomerNotFound(_))
    ));
}
