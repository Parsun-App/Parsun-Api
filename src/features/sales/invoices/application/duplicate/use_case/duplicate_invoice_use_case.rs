use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::sales::invoices::application::dto::response::invoice_detail_response::InvoiceDetailResponse;
use crate::features::sales::invoices::application::mappers::invoice_mapper::InvoiceMapper;
use crate::features::sales::shared::stock_allocations::invoice_allocations;
use crate::features::sales::invoices::domain::{
    entity::{invoice::Invoice, invoice_line::InvoiceLine, invoice_line_allocation::InvoiceLineAllocation},
    exceptions::InvoiceError,
    repository::invoice_repository::InvoiceRepository,
};

pub struct DuplicateInvoiceUseCase<R: InvoiceRepository> {
    repository: R,
}

impl<R: InvoiceRepository> DuplicateInvoiceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        new_customer_id: Option<Uuid>,
    ) -> Result<InvoiceDetailResponse, InvoiceError> {
        let original = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(InvoiceError::NotFound(id))?;

        let mut customer_id = original.customer_id();
        let mut customer_name = original.customer_name().to_owned();
        let mut customer_rif = original.customer_rif().to_owned();
        if let Some(new_customer_id) = new_customer_id {
            let customer: Option<(String, String)> =
                db::query!("SELECT legal_name, rif FROM customers WHERE id = {new_customer_id}")
                    .select_one_as()
                    .await?;
            let Some((name, rif)) = customer else {
                return Err(InvoiceError::Validation(format!(
                    "Customer not found: {new_customer_id}"
                )));
            };
            customer_id = new_customer_id;
            customer_name = name;
            customer_rif = rif;
        }

        let year: Option<i32> = db::query!("SELECT EXTRACT(YEAR FROM CURRENT_DATE)::int AS year")
            .scalar::<i32>()
            .await?;
        let year = year.unwrap_or(0);
        let sequence = self.repository.next_sequence_for_year(year).await?;
        let invoice_number = format!("INV-{year}-{sequence:05}");
        let today: Option<String> = db::query!("SELECT CURRENT_DATE::text AS today")
            .scalar::<String>()
            .await?;
        let today = today.unwrap_or_default();

        let mut lines = Vec::new();
        for line in original.lines() {
            let allocations = line
                .allocations()
                .iter()
                .map(|allocation| InvoiceLineAllocation::create(allocation.warehouse_id(), allocation.allocated()))
                .collect();
            let mut copied = InvoiceLine::create(
                line.product_id(),
                line.product_name().to_owned(),
                line.product_code().to_owned(),
                line.quantity(),
                line.unit_price(),
                allocations,
            );
            copied.apply_lot(
                line.sell_by_lot(),
                line.lot_type().map(str::to_owned),
                line.units_per_lot(),
                line.base_quantity(),
            );
            lines.push(copied);
        }

        let invoice = Invoice::create(
            invoice_number,
            customer_id,
            customer_name,
            customer_rif,
            original.created_by(),
            original.created_by_name().to_owned(),
            None,
            None,
            Vec::new(),
            Vec::new(),
            original.payment_type().to_owned(),
            original.notes().map(str::to_owned),
            lines,
            today.clone(),
            today,
        )?;
        let allocations = invoice_allocations(&invoice);
        SalesStockService::reserve(&allocations).await?;
        let saved = match self.repository.save(&invoice).await {
            Ok(saved) => saved,
            Err(error) => {
                let _ = SalesStockService::release(&allocations).await;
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
