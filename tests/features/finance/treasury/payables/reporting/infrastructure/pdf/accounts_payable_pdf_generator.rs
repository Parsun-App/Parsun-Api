use crate::support::pdf::pdf_text;
use app::features::finance::treasury::payables::application::dto::response::supplier_debt_list_response::SupplierDebtListResponse;
use app::features::finance::treasury::payables::reporting::infrastructure::pdf::accounts_payable_pdf_generator::AccountsPayablePdfGenerator;

#[test]
fn renders_accounts_payable_rows_and_total() {
    let rows = vec![SupplierDebtListResponse {
        supplier_id: uuid::Uuid::new_v4(),
        supplier_name: "Proveedor Uno".into(),
        supplier_alias: "Proveedor Uno, C.A.".into(),
        supplier_rif: "J-12345678-9".into(),
        total_debt: 150.0,
        pending_payments_amount: 20.0,
        pending_purchases_count: 2,
        oldest_due_date: Some("2026-01-15".into()),
        credit_days: 30,
        credit_limit: 500.0,
        available_credit: 370.0,
        supplier_balance: 20.0,
    }];
    let bytes = AccountsPayablePdfGenerator::generate(&rows, "2026-12-16");
    assert!(bytes.starts_with(b"%PDF"));
    let text = pdf_text(&bytes);
    assert!(text.contains("Proveedor Uno"));
    assert!(text.contains("J-12345678-9"));
    assert!(text.contains("Cuentas por Pagar"));
}
