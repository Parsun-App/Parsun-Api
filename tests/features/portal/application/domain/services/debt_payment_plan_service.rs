use app::features::portal::application::domain::entity::InvoiceBalance;
use app::features::portal::application::domain::services::debt_payment_plan_service::DebtPaymentPlanService;
use app::features::portal::application::exceptions::portal_exception::PortalError;
use laravel::numeric::Decimal;
use uuid::Uuid;

fn balances() -> Vec<InvoiceBalance> {
    vec![
        InvoiceBalance {
            invoice_id: Uuid::new_v4(),
            issue_date: "2026-10-01".into(),
            remaining_amount: Decimal::from(40),
        },
        InvoiceBalance {
            invoice_id: Uuid::new_v4(),
            issue_date: "2026-11-01".into(),
            remaining_amount: Decimal::from(60),
        },
        InvoiceBalance {
            invoice_id: Uuid::new_v4(),
            issue_date: "2026-12-01".into(),
            remaining_amount: Decimal::from(0),
        },
    ]
}

#[test]
fn computes_outstanding_total() {
    assert_eq!(DebtPaymentPlanService::outstanding(&balances()), Decimal::from(100));
    assert_eq!(DebtPaymentPlanService::outstanding(&[]), Decimal::from(0));
}

#[test]
fn plans_payment_oldest_invoice_first() {
    let list = balances();
    let plan = DebtPaymentPlanService::plan(&list, Decimal::from(70)).unwrap();
    assert_eq!(plan.len(), 2);
    assert_eq!(plan[0], (list[0].invoice_id, Decimal::from(40)));
    assert_eq!(plan[1], (list[1].invoice_id, Decimal::from(30)));

    let exact = DebtPaymentPlanService::plan(&list, Decimal::from(100)).unwrap();
    assert_eq!(exact.len(), 2);
}

#[test]
fn rejects_payment_above_outstanding_debt() {
    let list = balances();
    let error = DebtPaymentPlanService::plan(&list, Decimal::from(101)).unwrap_err();
    assert!(matches!(error, PortalError::Validation(_)));
}
