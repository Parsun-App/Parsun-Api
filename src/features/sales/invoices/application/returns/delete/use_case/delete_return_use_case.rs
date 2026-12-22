use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::sales::invoices::domain::{
    exceptions::ReturnError, repository::return_repository::ReturnRepository, services::invoice_operation_policy,
};
use crate::features::sales::shared::stock_allocations::return_allocations;

pub struct DeleteReturnUseCase<R: ReturnRepository> {
    repository: R,
}

impl<R: ReturnRepository> DeleteReturnUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        invoice_id: Uuid,
        id: Uuid,
        _authenticated_user_id: Uuid,
        _user_name: &str,
    ) -> Result<(), ReturnError> {
        let returned = self.repository.find_by_id(id).await?.ok_or(ReturnError::NotFound(id))?;
        if returned.invoice_id() != invoice_id {
            return Err(ReturnError::NotFound(id));
        }
        let invoice_status: Option<String> = db::query!("SELECT status FROM invoices WHERE id = {invoice_id}")
            .scalar::<String>()
            .await?;
        let Some(invoice_status) = invoice_status else {
            return Err(ReturnError::NotFound(invoice_id));
        };
        if !invoice_operation_policy::allows_returns(&invoice_status) {
            return Err(ReturnError::InvalidState(format!(
                "La factura {invoice_id} no acepta devoluciones. Estado actual: {invoice_status}"
            )));
        }
        let total = returned.total();
        let allocations = return_allocations(&returned);
        for line in returned.lines() {
            let invoice_line_id = line.invoice_line_id();
            let quantity = line.quantity();
            db::query!(
                "UPDATE invoice_lines
                 SET returned_quantity = GREATEST(returned_quantity - {quantity}::numeric, 0)
                 WHERE id = {invoice_line_id}"
            )
            .update()
            .await?;
        }
        db::query!(
            "UPDATE invoices SET returned_total = GREATEST(returned_total - {total}::numeric, 0),
                    updated_at = CURRENT_TIMESTAMP WHERE id = {invoice_id}"
        )
        .update()
        .await?;
        let has_returned: Option<bool> = db::query!(
            "SELECT EXISTS(SELECT 1 FROM invoice_lines WHERE invoice_id = {invoice_id} AND returned_quantity > 0)"
        )
        .scalar::<bool>()
        .await?;
        let all_fully: Option<bool> = db::query!(
            "SELECT NOT EXISTS (
                SELECT 1 FROM invoice_lines WHERE invoice_id = {invoice_id} AND returned_quantity < quantity
             ) AS full"
        )
        .scalar::<bool>()
        .await?;
        let has_returned = has_returned.unwrap_or(false);
        let all_fully = all_fully.unwrap_or(false);
        let new_return_status: Option<String> = if !has_returned {
            None
        } else if all_fully {
            Some("FULL".to_owned())
        } else {
            Some("PARTIAL".to_owned())
        };
        db::query!(
            "UPDATE invoices SET return_status = {new_return_status},
                    status = CASE WHEN status = 'FULLY_RETURNED' THEN 'PENDING_PAYMENT' ELSE status END,
                    updated_at = CURRENT_TIMESTAMP
             WHERE id = {invoice_id}"
        )
        .update()
        .await?;
        SalesStockService::deduct(
            &allocations,
            "EXIT",
            "RETURN",
            returned.id(),
            returned.return_number(),
            &format!("Devolución eliminada {}", returned.return_number()),
        )
        .await?;
        self.repository.delete(id).await
    }
}
