use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::receivables::infrastructure::persistence::adapters::receivables_repository_adapter::ReceivablesRepositoryAdapter;
use crate::features::finance::treasury::receivables::reporting::infrastructure::pdf::accounts_receivable_report_pdf_generator::AccountsReceivableReportPdfGenerator;

pub struct GenerateAccountsReceivableReportPdfUseCase;

impl GenerateAccountsReceivableReportPdfUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        customer_id: Option<Uuid>,
        overdue_only: bool,
        date_from: Option<String>,
        date_to: Option<String>,
    ) -> FinanceResult<Vec<u8>> {
        let rows = ReceivablesRepositoryAdapter::new()
            .find_accounts_receivable_for_report(customer_id, overdue_only, date_from.clone(), date_to.clone())
            .await?;
        let mut total_receivable = Decimal::from(0);
        let mut not_yet_due = Decimal::from(0);
        let mut overdue = Decimal::from(0);
        let mut exceeded = 0;
        for row in &rows {
            total_receivable = total_receivable + row.pending_balance.clone();
            not_yet_due = not_yet_due + row.age0_30.clone();
            let row_overdue =
                row.age31_60.clone() + row.age61_90.clone() + row.age91_120.clone() + row.age120_plus.clone();
            overdue = overdue + row_overdue;
            if row.pending_balance > row.credit_limit {
                exceeded += 1;
            }
        }
        Ok(AccountsReceivableReportPdfGenerator::generate(
            &rows,
            &total_receivable,
            &not_yet_due,
            &overdue,
            exceeded,
            date_from.as_deref(),
            date_to.as_deref(),
        ))
    }
}
