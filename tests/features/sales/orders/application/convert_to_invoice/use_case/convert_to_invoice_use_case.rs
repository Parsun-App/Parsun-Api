use std::sync::{Arc, Mutex};

use app::features::sales::orders::{
    application::convert_to_invoice::{
        request::convert_to_invoice_request::ConvertToInvoiceRequest,
        use_case::convert_to_invoice_use_case::ConvertToInvoiceUseCase,
    },
    domain::{
        entity::{
            order::{Order, OrderListFilters, OrderListProjection},
            order_line::OrderLine,
        },
        exceptions::OrderError,
        repository::order_repository::OrderRepository,
    },
};
use uuid::Uuid;

#[derive(Clone, Default)]
struct FakeOrderRepository(Arc<Mutex<Vec<Order>>>);

impl OrderRepository for FakeOrderRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Order>, OrderError> {
        Ok(self.0.lock().expect("lock").iter().find(|o| o.id() == id).cloned())
    }

    async fn save(&self, order: &Order) -> Result<Order, OrderError> {
        Ok(order.clone())
    }

    async fn delete_by_id(&self, _id: Uuid) -> Result<(), OrderError> {
        Ok(())
    }

    async fn next_sequence_for_year(&self, _year: i32) -> Result<i32, OrderError> {
        Ok(1)
    }

    async fn find_page(&self, _filters: &OrderListFilters) -> Result<(Vec<OrderListProjection>, i64), OrderError> {
        Ok((Vec::new(), 0))
    }
}

fn order() -> Order {
    Order::create(
        "ORD-2026-00001".into(),
        Uuid::new_v4(),
        "Cliente".into(),
        "J-12345678-9".into(),
        None,
        None,
        None,
        vec![OrderLine::create(
            Uuid::new_v4(),
            "Harina".into(),
            "P-001".into(),
            None,
            1.0,
            10.0,
            false,
            None,
            None,
            1.0,
            Vec::new(),
        )],
    )
    .expect("order")
}

fn request(payment_type: Option<&str>) -> ConvertToInvoiceRequest {
    ConvertToInvoiceRequest {
        payment_type: payment_type.map(str::to_owned),
        confirmation_password: None,
        use_balance: None,
        balance_amount: None,
        payment_method_id: None,
        payment_splits: None,
        issue_date: Some("2026-12-16".into()),
    }
}

#[tokio::test]
async fn rejects_missing_non_confirmed_and_invalid_payment_without_db() {
    let use_case = ConvertToInvoiceUseCase::new(FakeOrderRepository::default());
    let error = use_case
        .execute(Uuid::new_v4(), request(Some("CASH")), Uuid::new_v4())
        .await
        .expect_err("missing");
    assert!(matches!(error, OrderError::NotFound(_)));

    let draft = order();
    let draft_id = draft.id();
    let use_case = ConvertToInvoiceUseCase::new(FakeOrderRepository(Arc::new(Mutex::new(vec![draft]))));
    let error = use_case
        .execute(draft_id, request(Some("CASH")), Uuid::new_v4())
        .await
        .expect_err("draft");
    assert!(matches!(error, OrderError::InvalidState(_)));

    let mut confirmed = order();
    confirmed.confirm().expect("confirm");
    let confirmed_id = confirmed.id();
    let use_case = ConvertToInvoiceUseCase::new(FakeOrderRepository(Arc::new(Mutex::new(vec![confirmed]))));
    let error = use_case
        .execute(confirmed_id, request(Some("OTHER")), Uuid::new_v4())
        .await
        .expect_err("payment");
    assert!(matches!(error, OrderError::Validation(_)));
}
