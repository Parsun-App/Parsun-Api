use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::sales::invoices::application::dto::response::invoice_detail_response::InvoiceDetailResponse;
use crate::features::sales::invoices::application::mappers::invoice_mapper::InvoiceMapper;
use crate::features::sales::shared::stock_allocations::invoice_allocations;
use crate::features::sales::invoices::application::update::request::update_invoice_request::UpdateInvoiceRequest;
use crate::features::sales::invoices::domain::{
    entity::{invoice_line::InvoiceLine, invoice_line_allocation::InvoiceLineAllocation},
    exceptions::InvoiceError,
    repository::invoice_repository::InvoiceRepository,
};

#[derive(Debug, db::FromRow)]
struct ProductRow {
    name: String,
    code: String,
    sell_by_lot: bool,
    lot_type: Option<String>,
    units_per_lot: Option<i32>,
}

pub struct UpdateInvoiceUseCase<R: InvoiceRepository> {
    repository: R,
}

impl<R: InvoiceRepository> UpdateInvoiceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: UpdateInvoiceRequest,
    ) -> Result<InvoiceDetailResponse, InvoiceError> {
        let mut invoice = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(InvoiceError::NotFound(id))?;
        let payment_type = request
            .payment_type
            .map(|value| value.to_uppercase())
            .filter(|value| value == "CASH" || value == "CREDIT")
            .ok_or_else(|| InvoiceError::Validation("Payment type is required".into()))?;

        let line_requests = request.lines.unwrap_or_default();
        if line_requests.is_empty() {
            return Err(InvoiceError::Validation("At least one invoice line is required".into()));
        }
        let mut lines = Vec::with_capacity(line_requests.len());
        for line_request in line_requests {
            let product_id = line_request
                .product_id
                .ok_or_else(|| InvoiceError::Validation("Product is required".into()))?;
            let quantity = line_request
                .quantity
                .ok_or_else(|| InvoiceError::Validation("Quantity is required".into()))?;
            let unit_price = line_request
                .unit_price
                .ok_or_else(|| InvoiceError::Validation("Unit price is required".into()))?;
            if quantity <= 0.0 {
                return Err(InvoiceError::Validation("Quantity must be greater than zero".into()));
            }
            if unit_price < 0.0 {
                return Err(InvoiceError::Validation(
                    "Unit price must be greater than or equal to zero".into(),
                ));
            }
            let product: Option<ProductRow> = db::query!(
                "SELECT name, code, sell_by_lot, lot_type, units_per_lot FROM products WHERE id = {product_id}"
            )
            .select_one_as()
            .await?;
            let Some(product) = product else {
                return Err(InvoiceError::Validation(format!("Product not found: {product_id}")));
            };
            let allocation_requests = line_request.warehouse_allocations.unwrap_or_default();
            if allocation_requests.is_empty() {
                return Err(InvoiceError::Validation(
                    "At least one warehouse allocation is required".into(),
                ));
            }
            let allocations = allocation_requests
                .into_iter()
                .map(|allocation_request| {
                    InvoiceLineAllocation::create(
                        allocation_request.warehouse_id.unwrap_or_else(Uuid::nil),
                        allocation_request.allocated.unwrap_or(0.0),
                    )
                })
                .collect();
            let mut line = InvoiceLine::create(
                product_id,
                product.name,
                product.code,
                quantity,
                unit_price,
                allocations,
            );
            let base_quantity = if product.sell_by_lot {
                match product.units_per_lot {
                    Some(units) => quantity * units as f64,
                    None => quantity,
                }
            } else {
                quantity
            };
            line.apply_lot(
                product.sell_by_lot,
                product.lot_type,
                product.units_per_lot,
                base_quantity,
            );
            lines.push(line);
        }
        let previous_allocations = invoice_allocations(&invoice);
        invoice.update(payment_type, request.notes, lines)?;
        if let Some(issue_date) = request.issue_date {
            let customer_id = invoice.customer_id();
            let credit_days: Option<i32> = db::query!("SELECT credit_days FROM customers WHERE id = {customer_id}")
                .scalar::<i32>()
                .await?;
            let credit_days = credit_days.unwrap_or(0);
            let due_date: Option<String> =
                db::query!("SELECT ({issue_date}::date + {credit_days} * INTERVAL '1 day')::date::text AS due_date")
                    .scalar::<String>()
                    .await?;
            invoice.update_dates(issue_date, due_date.unwrap_or_default())?;
        }
        let next_allocations = invoice_allocations(&invoice);
        SalesStockService::replace_reservation(&previous_allocations, &next_allocations).await?;
        let saved = match self.repository.save(&invoice).await {
            Ok(saved) => saved,
            Err(error) => {
                let _ = SalesStockService::replace_reservation(&next_allocations, &previous_allocations).await;
                return Err(error);
            }
        };
        Ok(InvoiceMapper::to_detail_response(
            &saved,
            0.0,
            0.0,
            Vec::new(),
            Vec::new(),
        ))
    }
}
