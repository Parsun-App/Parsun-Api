use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::sales::invoices::application::returns::create::request::create_return_request::CreateReturnRequest;
use crate::features::sales::invoices::application::returns::dto::response::return_response::ReturnResponse;
use crate::features::sales::invoices::application::returns::mappers::return_mapper::ReturnMapper;
use crate::features::sales::invoices::application::services::invoice_status_service::recalculate_invoice_status;
use crate::features::sales::invoices::domain::{
    entity::{r#return::Return, return_line::ReturnLine, return_line_allocation::ReturnLineAllocation},
    exceptions::ReturnError,
    repository::return_repository::ReturnRepository,
    services::invoice_operation_policy,
};
use crate::features::sales::shared::stock_allocations::return_allocations;

const EPSILON: f64 = 0.005;

#[derive(Debug, db::FromRow)]
struct InvoiceReturnRow {
    status: String,
    customer_id: Uuid,
    subtotal: f64,
    returned_total: f64,
    credits: f64,
    debits: f64,
}

#[derive(Debug, db::FromRow)]
struct InvoiceLineData {
    product_id: Uuid,
    quantity: f64,
    returned_quantity: f64,
    unit_price: f64,
}

#[derive(Debug, db::FromRow)]
struct InvoiceReturnState {
    subtotal: f64,
    returned_total: f64,
    credits: f64,
    debits: f64,
    all_fully: bool,
    has_returned: bool,
}

struct PreparedLine {
    invoice_line_id: Uuid,
    product_id: Uuid,
    quantity: f64,
    gross_amount: f64,
    allocations: Vec<ReturnLineAllocation>,
}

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

        let invoice: Option<InvoiceReturnRow> = db::query!(
            "SELECT i.status, i.customer_id, i.subtotal::float8 AS subtotal,
                    i.returned_total::float8 AS returned_total,
                    COALESCE((SELECT SUM(cn.amount) FROM credit_notes cn WHERE cn.invoice_id = i.id), 0)::float8 AS credits,
                    COALESCE((SELECT SUM(dn.amount) FROM debit_notes dn WHERE dn.invoice_id = i.id), 0)::float8 AS debits
             FROM invoices i WHERE i.id = {invoice_id}"
        )
        .select_one_as()
        .await?;
        let Some(invoice) = invoice else {
            return Err(ReturnError::NotFound(invoice_id));
        };
        if !invoice_operation_policy::allows_returns(&invoice.status) {
            return Err(ReturnError::InvalidState(format!(
                "La factura {invoice_id} no acepta devoluciones. Estado actual: {}",
                invoice.status
            )));
        }

        let line_requests = request.lines.unwrap_or_default();
        if line_requests.is_empty() {
            return Err(ReturnError::Validation("At least one return line is required".into()));
        }

        let mut prepared_lines = Vec::with_capacity(line_requests.len());
        let mut requested_by_line: HashMap<Uuid, f64> = HashMap::new();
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
            if unit_price < 0.0 || subtotal < 0.0 {
                return Err(ReturnError::Validation(
                    "Unit price and subtotal must be greater than or equal to zero".into(),
                ));
            }

            let invoice_line: Option<InvoiceLineData> = db::query!(
                "SELECT product_id, quantity::float8 AS quantity,
                        returned_quantity::float8 AS returned_quantity,
                        unit_price::float8 AS unit_price
                 FROM invoice_lines WHERE id = {invoice_line_id} AND invoice_id = {invoice_id}"
            )
            .select_one_as()
            .await?;
            let Some(invoice_line) = invoice_line else {
                return Err(ReturnError::Validation(
                    "Return line does not belong to this invoice".into(),
                ));
            };
            if product_id != invoice_line.product_id {
                return Err(ReturnError::Validation(
                    "Return line product does not match the invoice line".into(),
                ));
            }
            if (unit_price - invoice_line.unit_price).abs() > EPSILON {
                return Err(ReturnError::Validation(
                    "Return line unit price does not match the invoice line".into(),
                ));
            }
            let gross_amount = quantity * invoice_line.unit_price;
            if (subtotal - gross_amount).abs() > EPSILON {
                return Err(ReturnError::Validation(
                    "Return line subtotal does not match quantity and unit price".into(),
                ));
            }

            let cumulative = requested_by_line.entry(invoice_line_id).or_insert(0.0);
            let next_returned = invoice_line.returned_quantity + *cumulative + quantity;
            if next_returned > invoice_line.quantity + 1e-9 {
                return Err(ReturnError::InvalidState(format!(
                    "La cantidad devuelta ({}) excede la cantidad original ({}) de la linea {}",
                    next_returned, invoice_line.quantity, invoice_line_id
                )));
            }
            *cumulative += quantity;

            let allocation_requests = line_request.allocations.unwrap_or_default();
            if allocation_requests.is_empty() {
                return Err(ReturnError::Validation("At least one allocation is required".into()));
            }
            let mut allocation_sum = 0.0;
            let mut allocations = Vec::with_capacity(allocation_requests.len());
            for allocation in allocation_requests {
                let warehouse_id = allocation
                    .warehouse_id
                    .ok_or_else(|| ReturnError::Validation("Allocation warehouse is required".into()))?;
                if warehouse_id.is_nil() {
                    return Err(ReturnError::Validation("Allocation warehouse is required".into()));
                }
                let allocated = allocation.allocated.unwrap_or(0.0);
                if allocated <= 0.0 {
                    return Err(ReturnError::Validation(
                        "Allocated quantity must be greater than zero".into(),
                    ));
                }
                let warehouse_exists: bool =
                    db::query!("SELECT EXISTS(SELECT 1 FROM warehouses WHERE id = {warehouse_id})")
                        .scalar::<bool>()
                        .await?
                        .unwrap_or(false);
                if !warehouse_exists {
                    return Err(ReturnError::Validation(format!("Warehouse not found: {warehouse_id}")));
                }
                allocation_sum += allocated;
                allocations.push(ReturnLineAllocation::create(warehouse_id, allocated));
            }
            if (allocation_sum - quantity).abs() > 1e-6 {
                return Err(ReturnError::Validation(
                    "Allocations must add up to the returned quantity".into(),
                ));
            }

            prepared_lines.push(PreparedLine {
                invoice_line_id,
                product_id: invoice_line.product_id,
                quantity,
                gross_amount,
                allocations,
            });
        }

        let goods_reduction = (invoice.credits - invoice.debits).max(0.0);
        let returnable_total = (invoice.subtotal - invoice.returned_total - goods_reduction).max(0.0);
        if returnable_total <= EPSILON {
            return Err(ReturnError::InvalidState(
                "La factura no tiene monto disponible para devolver".into(),
            ));
        }

        let gross_total: f64 = prepared_lines.iter().map(|line| line.gross_amount).sum();
        let target_total = gross_total.min(returnable_total);
        let line_subtotals = distribute_subtotals(&prepared_lines, target_total);
        let lines: Vec<ReturnLine> = prepared_lines
            .into_iter()
            .zip(line_subtotals)
            .map(|(prepared, subtotal)| {
                let unit_price = if prepared.quantity > 0.0 {
                    round_money(subtotal / prepared.quantity)
                } else {
                    0.0
                };
                ReturnLine::create(
                    prepared.invoice_line_id,
                    prepared.product_id,
                    prepared.quantity,
                    unit_price,
                    subtotal,
                    prepared.allocations,
                )
            })
            .collect();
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
            invoice.customer_id,
            return_type.clone(),
            reason,
            total,
            authenticated_user_id,
            user_name.to_owned(),
            lines,
        )?;

        let failure: Arc<Mutex<Option<ReturnError>>> = Arc::new(Mutex::new(None));
        let failure_slot = Arc::clone(&failure);
        let transaction_result = db::transaction(async move |_| {
            let outcome: Result<(Return, String, String, String), ReturnError> = async {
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

                let state: Option<InvoiceReturnState> = db::query!(
                    "SELECT i.subtotal::float8 AS subtotal,
                            i.returned_total::float8 AS returned_total,
                            COALESCE((SELECT SUM(cn.amount) FROM credit_notes cn WHERE cn.invoice_id = i.id), 0)::float8 AS credits,
                            COALESCE((SELECT SUM(dn.amount) FROM debit_notes dn WHERE dn.invoice_id = i.id), 0)::float8 AS debits,
                            NOT EXISTS (
                                SELECT 1 FROM invoice_lines WHERE invoice_id = {invoice_id} AND returned_quantity < quantity
                            ) AS all_fully,
                            EXISTS (
                                SELECT 1 FROM invoice_lines WHERE invoice_id = {invoice_id} AND returned_quantity > 0
                            ) AS has_returned
                     FROM invoices i WHERE i.id = {invoice_id}"
                )
                .select_one_as()
                .await?;
                let Some(state) = state else {
                    return Err(ReturnError::NotFound(invoice_id));
                };
                let return_status = if state.all_fully { "FULL" } else { "PARTIAL" };
                let close_invoice = state.all_fully || return_type == "AUTOMATIC";
                let effective_total = state.subtotal - state.returned_total - state.credits + state.debits;
                if close_invoice && effective_total <= EPSILON {
                    db::query!(
                        "UPDATE invoices SET return_status = {return_status}, status = 'FULLY_RETURNED',
                                updated_at = CURRENT_TIMESTAMP WHERE id = {invoice_id}"
                    )
                    .update()
                    .await?;
                } else {
                    db::query!(
                        "UPDATE invoices SET return_status = {return_status},
                                updated_at = CURRENT_TIMESTAMP WHERE id = {invoice_id}"
                    )
                    .update()
                    .await?;
                    recalculate_invoice_status(invoice_id)
                        .await
                        .map_err(ReturnError::from)?;
                }

                let invoice_info: Option<(String, String, String)> = db::query!(
                    "SELECT invoice_number, customer_name, customer_rif FROM invoices WHERE id = {invoice_id}"
                )
                .select_one_as()
                .await?;
                let (invoice_number, customer_name, customer_rif) =
                    invoice_info.unwrap_or_else(|| (String::new(), String::new(), String::new()));
                Ok((saved, invoice_number, customer_name, customer_rif))
            }
            .await;
            match outcome {
                Ok(value) => Ok(value),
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
            Ok((saved, invoice_number, customer_name, customer_rif)) => Ok(ReturnMapper::to_response(
                &saved,
                &invoice_number,
                &customer_name,
                &customer_rif,
            )),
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

fn round_money(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn distribute_subtotals(lines: &[PreparedLine], target: f64) -> Vec<f64> {
    let gross: Vec<f64> = lines.iter().map(|line| line.gross_amount).collect();
    let gross_total: f64 = gross.iter().sum();
    if gross_total <= 0.0 || target <= 0.0 {
        return vec![0.0; gross.len()];
    }
    if (gross_total - target).abs() < EPSILON {
        return gross;
    }
    let target_cents = (target * 100.0).round() as i64;
    let mut remaining = target_cents;
    let mut cents = vec![0i64; gross.len()];
    for (index, amount) in gross.iter().enumerate() {
        if index + 1 == gross.len() {
            cents[index] = remaining;
        } else {
            let proportional = ((amount / gross_total) * target_cents as f64).round() as i64;
            let allocated = proportional.clamp(0, remaining);
            cents[index] = allocated;
            remaining -= allocated;
        }
    }
    cents.into_iter().map(|value| value as f64 / 100.0).collect()
}
