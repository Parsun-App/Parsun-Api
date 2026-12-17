use crate::support::pdf::pdf_text;
use app::features::finance::treasury::receivables::application::ports::out::model::accounts_receivable_row::AccountsReceivableRow;
use app::features::finance::treasury::receivables::reporting::infrastructure::pdf::accounts_receivable_report_pdf_generator::AccountsReceivableReportPdfGenerator;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn renders_accounts_receivable_rows_and_totals(_app: Application) {
    let rows = vec![AccountsReceivableRow {
        customer_id: uuid::Uuid::new_v4(),
        customer_name: "Cliente Uno".into(),
        rif: "J-12345678-9".into(),
        credit_limit: Decimal::from(1000),
        pending_balance: Decimal::from(250),
        available_credit: Decimal::from(750),
        age0_30: Decimal::from(250),
        age31_60: Decimal::from(0),
        age61_90: Decimal::from(0),
        age91_120: Decimal::from(0),
        age120_plus: Decimal::from(0),
    }];
    let bytes = AccountsReceivableReportPdfGenerator::generate(
        &rows,
        &Decimal::from(250),
        &Decimal::from(250),
        &Decimal::from(0),
        0,
        Some("2026-12-01"),
        Some("2026-12-31"),
    );
    assert!(bytes.starts_with(b"%PDF"));
    let text = pdf_text(&bytes);
    assert!(text.contains("Cliente Uno"));
    assert!(text.contains("250"));
}
