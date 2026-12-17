use app::features::portal::application::operations::use_case::GetPortalDashboardUseCase;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::{
    FakePortalRepository, sample_invoice, sample_order, sample_quote,
};

#[tokio::test]
async fn aggregates_dashboard_counts_and_pending_amount() {
    let customer = Uuid::new_v4();
    let repo = FakePortalRepository::new();
    {
        let mut state = repo.state.borrow_mut();
        state.quotes.push(sample_quote(Uuid::new_v4(), customer, "DRAFT"));
        state.quotes.push(sample_quote(Uuid::new_v4(), customer, "CONFIRMED"));
        state.orders.push(sample_order(Uuid::new_v4(), customer, "DRAFT"));
        state.orders.push(sample_order(Uuid::new_v4(), customer, "CONFIRMED"));
        state.orders.push(sample_order(Uuid::new_v4(), customer, "CANCELLED"));
        state.invoices.push(sample_invoice(
            Uuid::new_v4(),
            customer,
            "PENDING_PAYMENT",
            Decimal::from(100),
            Decimal::from(0),
        ));
        state.invoices.push(sample_invoice(
            Uuid::new_v4(),
            customer,
            "PARTIALLY_PAID",
            Decimal::from(80),
            Decimal::from(30),
        ));
        state.invoices.push(sample_invoice(
            Uuid::new_v4(),
            customer,
            "PAID",
            Decimal::from(50),
            Decimal::from(50),
        ));
    }

    let dashboard = GetPortalDashboardUseCase::new(repo).execute(customer).await.unwrap();
    assert_eq!(dashboard.draft_quotes, 1);
    assert_eq!(dashboard.confirmed_orders, 1);
    assert_eq!(dashboard.pending_orders, 1);
    assert_eq!(dashboard.pending_invoices, 2);
    assert_eq!(dashboard.pending_amount, 150.0);
    assert!(!dashboard.recent_activity.is_empty());
}
