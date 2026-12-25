use std::sync::{Arc, Mutex};

use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::platform::auth::authentication::application::services::auth_service;
use crate::features::sales::invoices::application::services::invoice_status_service::recalculate_invoice_status;
use crate::features::sales::invoices::application::returns::cancel::request::cancel_return_request::CancelReturnRequest;
use crate::features::sales::invoices::domain::{exceptions::ReturnError, repository::return_repository::ReturnRepository};
use crate::features::sales::shared::stock_allocations::return_allocations;

const EPSILON: f64 = 0.005;

#[derive(Debug, db::FromRow)]
struct InvoiceReturnState {
    subtotal: f64,
    returned_total: f64,
    credits: f64,
    debits: f64,
    has_returned: bool,
    all_fully: bool,
}

pub struct CancelReturnUseCase<R: ReturnRepository> {
    repository: R,
}

impl<R: ReturnRepository> CancelReturnUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_global(
        &self,
        id: Uuid,
        request: CancelReturnRequest,
        authenticated_user_id: Uuid,
        user_name: &str,
    ) -> Result<(), ReturnError> {
        let returned = self.repository.find_by_id(id).await?.ok_or(ReturnError::NotFound(id))?;
        self.execute(returned.invoice_id(), id, request, authenticated_user_id, user_name).await
    }

    pub async fn execute(
        &self,
        invoice_id: Uuid,
        id: Uuid,
        request: CancelReturnRequest,
        authenticated_user_id: Uuid,
        _user_name: &str,
    ) -> Result<(), ReturnError> {
        let reason = request
            .reason
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| ReturnError::Validation("Cancellation reason is required".into()))?;
        if reason.chars().count() > 500 {
            return Err(ReturnError::Validation(
                "Cancellation reason cannot exceed 500 characters".into(),
            ));
        }
        let password = request.confirmation_password.unwrap_or_default();
        auth_service::verify_password(authenticated_user_id, &password)
            .await
            .map_err(|error| ReturnError::Validation(error.to_string()))?;
        let returned = self.repository.find_by_id(id).await?.ok_or(ReturnError::NotFound(id))?;
        if returned.invoice_id() != invoice_id {
            return Err(ReturnError::NotFound(id));
        }
        if returned.is_cancelled() {
            return Err(ReturnError::InvalidState("Return is already cancelled".into()));
        }
        let invoice_status: Option<String> = db::query!("SELECT status FROM invoices WHERE id = {invoice_id}")
            .scalar::<String>()
            .await?;
        if invoice_status.is_none() {
            return Err(ReturnError::NotFound(invoice_id));
        }

        let failure: Arc<Mutex<Option<ReturnError>>> = Arc::new(Mutex::new(None));
        let failure_slot = Arc::clone(&failure);
        let transaction_result = db::transaction(async move |_| {
            let outcome: Result<(), ReturnError> = async {
                let total = returned.total();
                let allocations = return_allocations(&returned);
                SalesStockService::deduct(
                    &allocations,
                    "EXIT",
                    "RETURN",
                    returned.id(),
                    returned.return_number(),
                    &format!("Devolución cancelada {}", returned.return_number()),
                )
                .await?;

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

                let state: Option<InvoiceReturnState> = db::query!(
                    "SELECT i.subtotal::float8 AS subtotal,
                            i.returned_total::float8 AS returned_total,
                            COALESCE((SELECT SUM(cn.amount) FROM credit_notes cn WHERE cn.invoice_id = i.id), 0)::float8 AS credits,
                            COALESCE((SELECT SUM(dn.amount) FROM debit_notes dn WHERE dn.invoice_id = i.id), 0)::float8 AS debits,
                            EXISTS (
                                SELECT 1 FROM invoice_lines WHERE invoice_id = {invoice_id} AND returned_quantity > 0
                            ) AS has_returned,
                            NOT EXISTS (
                                SELECT 1 FROM invoice_lines WHERE invoice_id = {invoice_id} AND returned_quantity < quantity
                            ) AS all_fully
                     FROM invoices i WHERE i.id = {invoice_id}"
                )
                .select_one_as()
                .await?;
                let Some(state) = state else {
                    return Err(ReturnError::NotFound(invoice_id));
                };
                let new_return_status: Option<String> = if !state.has_returned {
                    None
                } else if state.all_fully {
                    Some("FULL".to_owned())
                } else {
                    Some("PARTIAL".to_owned())
                };
                let effective_total = state.subtotal - state.returned_total - state.credits + state.debits;
                if new_return_status.as_deref() == Some("FULL") && effective_total <= EPSILON {
                    db::query!(
                        "UPDATE invoices SET return_status = {new_return_status}, status = 'FULLY_RETURNED',
                                updated_at = CURRENT_TIMESTAMP WHERE id = {invoice_id}"
                    )
                    .update()
                    .await?;
                } else {
                    db::query!(
                        "UPDATE invoices SET return_status = {new_return_status},
                                updated_at = CURRENT_TIMESTAMP WHERE id = {invoice_id}"
                    )
                    .update()
                    .await?;
                    recalculate_invoice_status(invoice_id)
                        .await
                        .map_err(ReturnError::from)?;
                }

                self.repository.cancel(id, &reason, authenticated_user_id).await
            }
            .await;
            match outcome {
                Ok(()) => Ok(()),
                Err(error) => {
                    *failure_slot.lock().expect("lock") = Some(error);
                    Err(laravel::Error::new(
                        500,
                        std::io::Error::other("return transaction failed"),
                    ))
                }
            }
        })
        .await;
        match transaction_result {
            Ok(()) => Ok(()),
            Err(error) => {
                let domain_error = failure.lock().expect("lock").take();
                match domain_error {
                    Some(domain_error) => Err(domain_error),
                    None => Err(ReturnError::from(error)),
                }
            }
        }
    }
}
