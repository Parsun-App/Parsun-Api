use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::sales::invoices::application::returns::create::request::create_return_request::CreateReturnRequest;
use crate::features::sales::shared::stock_allocations::return_allocations;
use crate::features::sales::invoices::application::returns::dto::response::return_response::ReturnResponse;
use crate::features::sales::invoices::application::returns::mappers::return_mapper::ReturnMapper;
use crate::features::sales::invoices::domain::{
    entity::{r#return::Return, return_line::ReturnLine, return_line_allocation::ReturnLineAllocation},
    exceptions::ReturnError,
    repository::return_repository::ReturnRepository,
    services::invoice_operation_policy,
};

pub struct CreateReturnUseCase<R: ReturnRepository> {
    repository: R,
}

impl<R: ReturnRepository> CreateReturnUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        invoice_id: Uuid,
        request: CreateReturnRequest,
        authenticated_user_id: Uuid,
        user_name: &str,
    ) -> Result<ReturnResponse, ReturnError> {
        let return_type = request
            .return_type
            .map(|value| value.to_uppercase())
            .ok_or_else(|| ReturnError::Validation("Return type is required".into()))?;
        let reason = request
            .reason
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| ReturnError::Validation("Reason is required".into()))?;
        if reason.chars().count() > 500 {
            return Err(ReturnError::Validation("Reason must be at most 500 characters".into()));
        }

        let invoice: Option<(String, Uuid)> =
            db::query!("SELECT status, customer_id FROM invoices WHERE id = {invoice_id}")
                .select_one_as()
                .await?;
        let Some((invoice_status, customer_id)) = invoice else {
            return Err(ReturnError::NotFound(invoice_id));
        };
        if !invoice_operation_policy::allows_returns(&invoice_status) {
            return Err(ReturnError::InvalidState(format!(
                "La factura {invoice_id} no acepta devoluciones. Estado actual: {invoice_status}"
            )));
        }

        let line_requests = request.lines.unwrap_or_default();
        if line_requests.is_empty() {
            return Err(ReturnError::Validation("At least one return line is required".into()));
        }
        let mut lines = Vec::with_capacity(line_requests.len());
        for line_request in line_requests {
            let invoice_line_id = line_request
                .invoice_line_id
                .ok_or_else(|| ReturnError::Validation("Invoice line is required".into()))?;
            let product_id = line_request
                .product_id
                .ok_or_else(|| ReturnError::Validation("Product is required".into()))?;
            let quantity = line_request
                .quantity
                .ok_or_else(|| ReturnError::Validation("Quantity is required".into()))?;
            let unit_price = line_request
                .unit_price
                .ok_or_else(|| ReturnError::Validation("Unit price is required".into()))?;
            let subtotal = line_request
                .subtotal
                .ok_or_else(|| ReturnError::Validation("Subtotal is required".into()))?;
            if quantity <= 0.0 {
                return Err(ReturnError::Validation("Quantity must be greater than zero".into()));
            }
            if unit_price < 0.0 {
                return Err(ReturnError::Validation(
                    "Unit price must be greater than or equal to zero".into(),
                ));
            }
            let invoice_line: Option<(f64, f64)> = db::query!(
                "SELECT quantity::float8 AS quantity, returned_quantity::float8 AS returned_quantity
                 FROM invoice_lines WHERE id = {invoice_line_id} AND invoice_id = {invoice_id}"
            )
            .select_one_as()
            .await?;
            let Some((line_quantity, returned_quantity)) = invoice_line else {
                return Err(ReturnError::Validation(
                    "Return line does not belong to this invoice".into(),
                ));
            };
            if returned_quantity + quantity > line_quantity {
                return Err(ReturnError::InvalidState(format!(
                    "La cantidad devuelta ({}) excede la cantidad original ({}) de la linea {}",
                    returned_quantity + quantity,
                    line_quantity,
                    invoice_line_id
                )));
            }
            let allocation_requests = line_request.allocations.unwrap_or_default();
            if allocation_requests.is_empty() {
                return Err(ReturnError::Validation("At least one allocation is required".into()));
            }
            let allocations = allocation_requests
                .into_iter()
                .map(|allocation| {
                    ReturnLineAllocation::create(
                        allocation.warehouse_id.unwrap_or_else(Uuid::nil),
                        allocation.allocated.unwrap_or(0.0),
                    )
                })
                .collect();
            lines.push(ReturnLine::create(
                invoice_line_id,
                product_id,
                quantity,
                unit_price,
                subtotal,
                allocations,
            ));
        }

        let total: f64 = lines.iter().map(ReturnLine::subtotal).sum();
        let year: Option<i32> = db::query!("SELECT EXTRACT(YEAR FROM CURRENT_DATE)::int AS year")
            .scalar::<i32>()
            .await?;
        let year = year.unwrap_or(0);
        let sequence = self.repository.next_sequence_for_year(year).await?;
        let return_number = format!("RET-{year}-{sequence:04}");

        let returned = Return::create(
            return_number,
            invoice_id,
            customer_id,
            return_type.clone(),
            reason,
            total,
            authenticated_user_id,
            user_name.to_owned(),
            lines,
        )?;
        let saved = self.repository.save(&returned).await?;
        let allocations = return_allocations(&saved);
        SalesStockService::restore(
            &allocations,
            "RETURN_ENTRY",
            "RETURN",
            saved.id(),
            saved.return_number(),
            &format!("Devolución {}", saved.return_number()),
        )
        .await?;

        for line in saved.lines() {
            let invoice_line_id = line.invoice_line_id();
            let quantity = line.quantity();
            db::query!(
                "UPDATE invoice_lines SET returned_quantity = returned_quantity + {quantity}::numeric
                 WHERE id = {invoice_line_id}"
            )
            .update()
            .await?;
        }
        db::query!(
            "UPDATE invoices SET returned_total = returned_total + {total}::numeric,
                    updated_at = CURRENT_TIMESTAMP WHERE id = {invoice_id}"
        )
        .update()
        .await?;

        let all_fully: Option<bool> = db::query!(
            "SELECT NOT EXISTS (
                SELECT 1 FROM invoice_lines WHERE invoice_id = {invoice_id} AND returned_quantity < quantity
             ) AS full"
        )
        .scalar::<bool>()
        .await?;
        let all_fully = all_fully.unwrap_or(false);
        let return_status = if all_fully { "FULL" } else { "PARTIAL" };
        let close_invoice = all_fully || return_type == "AUTOMATIC";
        db::query!(
            "UPDATE invoices SET return_status = {return_status},
                    status = CASE WHEN {close_invoice} THEN 'FULLY_RETURNED' ELSE status END,
                    updated_at = CURRENT_TIMESTAMP
             WHERE id = {invoice_id}"
        )
        .update()
        .await?;

        let invoice_info: Option<(String, String, String)> =
            db::query!("SELECT invoice_number, customer_name, customer_rif FROM invoices WHERE id = {invoice_id}")
                .select_one_as()
                .await?;
        let (invoice_number, customer_name, customer_rif) =
            invoice_info.unwrap_or_else(|| (String::new(), String::new(), String::new()));
        Ok(ReturnMapper::to_response(
            &saved,
            &invoice_number,
            &customer_name,
            &customer_rif,
        ))
    }
}
