use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceError;
use crate::features::finance::treasury::payables::reporting::application::generate_accounts_payable_pdf::use_case::generate_accounts_payable_pdf_use_case::GenerateAccountsPayablePdfUseCase;
use crate::features::finance::treasury::shared::utils::current_date;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct AccountsPayablePdfQuery {
    pub supplier_id: Option<Uuid>,
    pub overdue_only: Option<bool>,
}

pub async fn accounts_payable_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<AccountsPayablePdfQuery>,
) -> laravel::Result<Download> {
    let bytes = GenerateAccountsPayablePdfUseCase::new()
        .execute(query.supplier_id, query.overdue_only.unwrap_or(false))
        .await
        .map_err(FinanceError::into_http)?;
    let today = current_date().await.map_err(FinanceError::into_http)?;
    let filename = format!("cuentas-por-pagar-{today}.pdf");
    Ok(Download::new(filename, bytes).content_type("application/pdf"))
}
