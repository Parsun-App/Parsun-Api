use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::sales::invoices::application::create::request::create_invoice_request::CreateInvoiceRequest;
use crate::features::sales::shared::stock_allocations::invoice_allocations;
use crate::features::sales::invoices::application::dto::response::invoice_detail_response::InvoiceDetailResponse;
use crate::features::sales::invoices::application::mappers::invoice_mapper::InvoiceMapper;
use crate::features::sales::invoices::domain::{
    entity::{invoice::Invoice, invoice_line::InvoiceLine, invoice_line_allocation::InvoiceLineAllocation},
    exceptions::InvoiceError,
    repository::invoice_repository::InvoiceRepository,
};
use crate::features::portal::application::domain::services::notification_service::NotificationService;

#[derive(Debug, db::FromRow)]
struct ProductRow {
    name: String,
    code: String,
    sell_by_lot: bool,
    lot_type: Option<String>,
    units_per_lot: Option<i32>,
}

#[derive(Debug, db::FromRow)]
struct OrderRow {
    customer_id: Uuid,
    customer_name: String,
    customer_rif: String,
    status: String,
}

#[derive(Debug, db::FromRow)]
struct OrderLineRow {
    id: Uuid,
    product_id: Uuid,
    product_name: String,
    product_code: String,
    quantity: f64,
    unit_price: f64,
    sell_by_lot: bool,
    lot_type: Option<String>,
    units_per_lot: Option<i32>,
    base_quantity: f64,
}

pub struct CreateInvoiceUseCase<R: InvoiceRepository> {
    repository: R,
}

impl<R: InvoiceRepository> CreateInvoiceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        request: CreateInvoiceRequest,
        authenticated_user_id: Uuid,
    ) -> Result<InvoiceDetailResponse, InvoiceError> {
        let payment_type = request
            .payment_type
            .as_deref()
            .map(|value| value.to_uppercase())
            .filter(|value| value == "CASH" || value == "CREDIT")
            .ok_or_else(|| InvoiceError::Validation("Payment type is required".into()))?;

        let actor_name: Option<String> =
            db::query!("SELECT first_name || ' ' || last_name FROM users WHERE id = {authenticated_user_id}")
                .scalar::<String>()
                .await?;
        let Some(actor_name) = actor_name else {
            return Err(InvoiceError::Validation("Usuario no encontrado".into()));
        };

        let order_ids = request.order_ids.unwrap_or_default();
        let quote_ids = request.quote_ids.unwrap_or_default();
        let mut primary_order_id: Option<Uuid> = None;
        let mut primary_order_number: Option<String> = None;
        let customer_id;
        let customer_name;
        let customer_rif;
        let lines;

        if let Some(order_id) = request.order_id {
            let order: Option<OrderRow> =
                db::query!("SELECT customer_id, customer_name, customer_rif, status FROM orders WHERE id = {order_id}")
                    .select_one_as()
                    .await?;
            let Some(order) = order else {
                return Err(InvoiceError::Validation(format!("Order not found: {order_id}")));
            };
            if order.status != "CONFIRMED" {
                return Err(InvoiceError::InvalidState(
                    "Only CONFIRMED orders can be invoiced".into(),
                ));
            }
            let order_number: Option<String> = db::query!("SELECT order_number FROM orders WHERE id = {order_id}")
                .scalar::<String>()
                .await?;
            customer_id = order.customer_id;
            customer_name = order.customer_name;
            customer_rif = order.customer_rif;
            primary_order_id = Some(order_id);
            primary_order_number = order_number;

            let order_lines: Vec<OrderLineRow> = db::query!(
                "SELECT id, product_id, product_name, product_code,
                        quantity::float8 AS quantity, unit_price::float8 AS unit_price,
                        sell_by_lot, lot_type, units_per_lot, base_quantity::float8 AS base_quantity
                 FROM order_lines WHERE order_id = {order_id} ORDER BY product_code, id"
            )
            .select_as()
            .await?;
            let mut built = Vec::with_capacity(order_lines.len());
            for order_line in order_lines {
                let line_id = order_line.id;
                let allocations: Vec<InvoiceLineAllocation> = db::query!(
                    "SELECT warehouse_id, allocated::float8 AS allocated
                     FROM order_line_allocations WHERE order_line_id = {line_id}"
                )
                .select_as::<(Uuid, f64)>()
                .await?
                .into_iter()
                .map(|(warehouse_id, allocated)| InvoiceLineAllocation::create(warehouse_id, allocated))
                .collect();
                let mut line = InvoiceLine::create(
                    order_line.product_id,
                    order_line.product_name,
                    order_line.product_code,
                    order_line.quantity,
                    order_line.unit_price,
                    allocations,
                );
                line.apply_lot(
                    order_line.sell_by_lot,
                    order_line.lot_type,
                    order_line.units_per_lot,
                    order_line.base_quantity,
                );
                built.push(line);
            }
            lines = built;
        } else {
            let requested_customer_id = request
                .customer_id
                .ok_or_else(|| InvoiceError::Validation("Customer is required".into()))?;
            let customer: Option<(String, String)> =
                db::query!("SELECT legal_name, rif FROM customers WHERE id = {requested_customer_id}")
                    .select_one_as()
                    .await?;
            let Some((name, rif)) = customer else {
                return Err(InvoiceError::Validation(format!(
                    "Customer not found: {requested_customer_id}"
                )));
            };
            customer_id = requested_customer_id;
            customer_name = name;
            customer_rif = rif;

            let line_requests = request.lines.unwrap_or_default();
            if line_requests.is_empty() {
                return Err(InvoiceError::Validation("At least one invoice line is required".into()));
            }
            let mut built = Vec::with_capacity(line_requests.len());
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
                let mut allocations = Vec::new();
                for allocation_request in allocation_requests {
                    let warehouse_id = allocation_request
                        .warehouse_id
                        .ok_or_else(|| InvoiceError::Validation("Warehouse is required".into()))?;
                    let allocated = allocation_request.allocated.unwrap_or(0.0);
                    if allocated <= 0.0 {
                        return Err(InvoiceError::Validation(
                            "Allocated quantity must be greater than zero".into(),
                        ));
                    }
                    allocations.push(InvoiceLineAllocation::create(warehouse_id, allocated));
                }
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
                built.push(line);
            }
            lines = built;
        }

        let mut link_order_ids = order_ids;
        if let Some(order_id) = primary_order_id {
            if !link_order_ids.contains(&order_id) {
                link_order_ids.push(order_id);
            }
        }
        self.validate_sources(&link_order_ids, &quote_ids, customer_id).await?;

        let customer_exists: bool = db::query!("SELECT EXISTS(SELECT 1 FROM customers WHERE id = {customer_id})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        if !customer_exists {
            return Err(InvoiceError::Validation(format!("Customer not found: {customer_id}")));
        }

        let credit_days: Option<i32> = db::query!("SELECT credit_days FROM customers WHERE id = {customer_id}")
            .scalar::<i32>()
            .await?;
        let credit_days = credit_days.unwrap_or(0);
        let issue_date = match request.issue_date {
            Some(value) => value,
            None => {
                let date: Option<String> = db::query!("SELECT CURRENT_DATE::text AS today")
                    .scalar::<String>()
                    .await?;
                date.unwrap_or_default()
            }
        };
        let due_date: Option<String> =
            db::query!("SELECT ({issue_date}::date + {credit_days} * INTERVAL '1 day')::date::text AS due_date")
                .scalar::<String>()
                .await?;
        let due_date = due_date.unwrap_or_else(|| issue_date.clone());
        let year: Option<i32> = db::query!("SELECT EXTRACT(YEAR FROM CURRENT_DATE)::int AS year")
            .scalar::<i32>()
            .await?;
        let year = year.unwrap_or(0);
        let sequence = self.repository.next_sequence_for_year(year).await?;
        let invoice_number = format!("INV-{year}-{sequence:05}");

        let mut invoice = Invoice::create(
            invoice_number,
            customer_id,
            customer_name,
            customer_rif,
            authenticated_user_id,
            actor_name,
            primary_order_id,
            primary_order_number,
            link_order_ids,
            quote_ids,
            payment_type,
            request.notes,
            lines,
            issue_date,
            due_date,
        )?;
        if primary_order_id.is_some() {
            invoice.confirm()?;
            let saved = self.repository.save(&invoice).await?;
            NotificationService::notify_customer(
                saved.customer_id(),
                "INVOICE_CREATED",
                "INVOICE",
                saved.id(),
                vec![saved.invoice_number().to_owned()],
            )
            .await?;
            return Ok(InvoiceMapper::to_detail_response(
                &saved,
                0.0,
                0.0,
                Vec::new(),
                Vec::new(),
            ));
        }
        let allocations = invoice_allocations(&invoice);
        SalesStockService::reserve(&allocations).await?;
        let saved = match self.repository.save(&invoice).await {
            Ok(saved) => saved,
            Err(error) => {
                let _ = SalesStockService::release(&allocations).await;
                return Err(error);
            }
        };
        NotificationService::notify_customer(
            saved.customer_id(),
            "INVOICE_CREATED",
            "INVOICE",
            saved.id(),
            vec![saved.invoice_number().to_owned()],
        )
        .await?;
        Ok(InvoiceMapper::to_detail_response(
            &saved,
            0.0,
            0.0,
            Vec::new(),
            Vec::new(),
        ))
    }

    async fn validate_sources(
        &self,
        order_ids: &[Uuid],
        quote_ids: &[Uuid],
        customer_id: Uuid,
    ) -> Result<(), InvoiceError> {
        for order_id in order_ids {
            let order: Option<OrderRow> =
                db::query!("SELECT customer_id, customer_name, customer_rif, status FROM orders WHERE id = {order_id}")
                    .select_one_as()
                    .await?;
            let Some(order) = order else {
                return Err(InvoiceError::Validation(format!("Order not found: {order_id}")));
            };
            if order.customer_id != customer_id {
                return Err(InvoiceError::Validation(format!(
                    "Order does not belong to the invoice customer: {order_id}"
                )));
            }
            if order.status != "DRAFT" && order.status != "CONFIRMED" {
                return Err(InvoiceError::Validation(format!(
                    "Only draft or confirmed orders can be linked to an invoice: {order_id}"
                )));
            }
        }
        for quote_id in quote_ids {
            let quote: Option<(Uuid, String)> =
                db::query!("SELECT customer_id, status FROM quotes WHERE id = {quote_id}")
                    .select_one_as()
                    .await?;
            let Some((quote_customer_id, quote_status)) = quote else {
                return Err(InvoiceError::Validation(format!("Quote not found: {quote_id}")));
            };
            if quote_customer_id != customer_id {
                return Err(InvoiceError::Validation(format!(
                    "Quote does not belong to the invoice customer: {quote_id}"
                )));
            }
            if quote_status != "DRAFT" {
                return Err(InvoiceError::Validation(format!(
                    "Only draft quotes can be linked to an invoice: {quote_id}"
                )));
            }
        }
        Ok(())
    }
}
