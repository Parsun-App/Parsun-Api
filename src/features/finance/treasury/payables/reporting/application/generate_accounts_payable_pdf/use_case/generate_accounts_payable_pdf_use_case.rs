use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::payables::application::dto::response::supplier_debt_list_response::SupplierDebtListResponse;
use crate::features::finance::treasury::payables::infrastructure::persistence::adapters::payables_repository_adapter::PayablesRepositoryAdapter;
use crate::features::finance::treasury::payables::reporting::infrastructure::pdf::accounts_payable_pdf_generator::AccountsPayablePdfGenerator;
use crate::features::finance::treasury::shared::utils::current_date;

pub struct GenerateAccountsPayablePdfUseCase;

impl GenerateAccountsPayablePdfUseCase {
    pub fn new() -> Self { Self }

    pub async fn execute(&self, supplier_id: Option<Uuid>, overdue_only: bool) -> FinanceResult<Vec<u8>> {
        let repository = PayablesRepositoryAdapter::new();
        let today = current_date().await?;
        let rows = if let Some(supplier_id) = supplier_id {
            let detail = repository.find_supplier_debt(supplier_id).await?;
            let oldest = detail
                .purchases_with_debt
                .iter()
                .filter_map(|purchase| purchase.due_date.clone())
                .min();
            let row = SupplierDebtListResponse {
                supplier_id: detail.supplier_id,
                supplier_name: detail.supplier_name,
                supplier_rif: detail.supplier_rif,
                total_debt: detail.total_debt,
                pending_payments_amount: detail.pending_payments_amount,
                pending_purchases_count: detail.pending_payments_count,
                oldest_due_date: oldest,
                credit_days: detail.credit_days,
                credit_limit: detail.credit_limit,
                available_credit: detail.available_credit,
                supplier_balance: detail.supplier_balance,
            };
            let matches = !overdue_only
                || row.oldest_due_date.as_deref().is_some_and(|due| due < today.as_str());
            if matches { vec![row] } else { Vec::new() }
        } else {
            repository
                .find_suppliers_with_debt_report(1000)
                .await?
                .into_iter()
                .filter(|row| {
                    !overdue_only
                        || row.oldest_due_date.as_deref().is_some_and(|due| due < today.as_str())
                })
                .collect()
        };
        Ok(AccountsPayablePdfGenerator::generate(&rows, &today))
    }
}
