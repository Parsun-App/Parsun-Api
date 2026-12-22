use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::platform::auth::authentication::application::services::auth_service;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::sales::quotes::application::convert_to_invoice::request::convert_quote_to_invoice_request::ConvertQuoteToInvoiceRequest;
use crate::features::sales::quotes::application::convert_to_invoice::response::quote_converted_to_invoice_response::QuoteConvertedToInvoiceResponse;
use crate::features::sales::quotes::domain::{exceptions::QuoteError, repository::quote_repository::QuoteRepository};
use crate::features::sales::shared::stock_allocations::quote_allocations;
use crate::features::sales::shared::invoice_payments::apply_convert_invoice_payment;

pub struct ConvertQuoteToInvoiceUseCase<R: QuoteRepository> {
    repository: R,
}

impl<R: QuoteRepository> ConvertQuoteToInvoiceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        quote_id: Uuid,
        request: ConvertQuoteToInvoiceRequest,
        authenticated_user_id: Uuid,
    ) -> Result<QuoteConvertedToInvoiceResponse, QuoteError> {
        let mut quote = self
            .repository
            .find_by_id(quote_id)
            .await?
            .ok_or(QuoteError::NotFound(quote_id))?;
        if quote.status() != "DRAFT" && quote.status() != "CUSTOMER_DRAFT" {
            return Err(QuoteError::State(
                "Only DRAFT quotes can be converted to invoices".into(),
            ));
        }
        if quote.status() == "CUSTOMER_DRAFT" && quote.lines().iter().any(|line| line.allocations().is_empty()) {
            return Err(QuoteError::State(
                "Customer draft quote requires warehouse stock assignment before conversion".into(),
            ));
        }

        let payment_type = request
            .payment_type
            .map(|value| value.to_uppercase())
            .filter(|value| value == "CASH" || value == "CREDIT")
            .ok_or_else(|| QuoteError::Validation("Payment type is required".into()))?;
        if let Some(password) = request
            .confirmation_password
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            auth_service::verify_password(authenticated_user_id, password)
                .await
                .map_err(|error| QuoteError::Validation(error.to_string()))?;
        }
        let actor_name: Option<String> =
            db::query!("SELECT first_name || ' ' || last_name FROM users WHERE id = {authenticated_user_id}")
                .scalar::<String>()
                .await?;
        let Some(actor_name) = actor_name else {
            return Err(QuoteError::Validation(format!(
                "User not found: {authenticated_user_id}"
            )));
        };

        let customer_id = quote.customer_id();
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
        let next: Option<i32> = db::query!(
            "INSERT INTO invoice_number_sequence (year, next_value)
             VALUES ({year}, 1)
             ON CONFLICT (year) DO UPDATE SET next_value = invoice_number_sequence.next_value + 1
             RETURNING next_value"
        )
        .insert_returning_as()
        .await?;
        let invoice_number = format!("INV-{year}-{:05}", next.unwrap_or(1));
        let invoice_id = Uuid::new_v4();
        let customer_name = quote.customer_name().to_owned();
        let customer_rif = quote.customer_rif().to_owned();
        let subtotal = quote.subtotal();
        let subtotal_decimal: Decimal = subtotal
            .to_string()
            .parse::<Decimal>()
            .unwrap_or_else(|_| Decimal::from(0));
        let status = if payment_type == "CASH" {
            "PAID"
        } else {
            "PENDING_PAYMENT"
        };

        db::query!(
            "INSERT INTO invoices (id, invoice_number, customer_id, customer_name, customer_rif,
                                   created_by, created_by_name, status, payment_type, subtotal,
                                   issue_date, due_date)
             VALUES ({invoice_id}, {invoice_number}, {customer_id}, {customer_name}, {customer_rif},
                     {authenticated_user_id}, {actor_name}, {status}, {payment_type},
                     {subtotal}::numeric, {issue_date}::date, {due_date}::date)"
        )
        .insert()
        .await?;

        for line in quote.lines() {
            let invoice_line_id = Uuid::new_v4();
            let product_id = line.product_id();
            let product_name = line.product_name().to_owned();
            let product_code = line.product_code().to_owned();
            let quantity = line.quantity();
            let unit_price = line.unit_price();
            let line_total = line.line_total();
            let sell_by_lot = line.sell_by_lot();
            let lot_type = line.lot_type().map(str::to_owned);
            let units_per_lot = line.units_per_lot();
            let base_quantity = line.base_quantity();
            db::query!(
                "INSERT INTO invoice_lines (id, invoice_id, product_id, product_name, product_code,
                                            quantity, unit_price, line_total, sell_by_lot, lot_type,
                                            units_per_lot, base_quantity)
                 VALUES ({invoice_line_id}, {invoice_id}, {product_id}, {product_name}, {product_code},
                         {quantity}::numeric, {unit_price}::numeric, {line_total}::numeric,
                         {sell_by_lot}, {lot_type}, {units_per_lot}, {base_quantity}::numeric)"
            )
            .insert()
            .await?;
            for allocation in line.allocations() {
                let allocation_id = Uuid::new_v4();
                let warehouse_id = allocation.warehouse_id();
                let allocated = allocation.allocated_quantity();
                db::query!(
                    "INSERT INTO invoice_line_allocations (id, invoice_line_id, warehouse_id, allocated)
                     VALUES ({allocation_id}, {invoice_line_id}, {warehouse_id}, {allocated}::numeric)"
                )
                .insert()
                .await?;
            }
        }

        db::query!(
            "INSERT INTO invoice_quote_links (invoice_id, quote_id) VALUES ({invoice_id}, {quote_id})
             ON CONFLICT (invoice_id, quote_id) DO NOTHING"
        )
        .insert()
        .await?;

        apply_convert_invoice_payment(
            invoice_id,
            &invoice_number,
            &issue_date,
            authenticated_user_id,
            &actor_name,
            request.use_balance,
            request.balance_amount,
            request.payment_splits,
            subtotal_decimal,
        )
        .await
        .map_err(QuoteError::Validation)?;

        let allocations = quote_allocations(&quote);
        let quote_number = quote.quote_number().to_owned();
        quote.mark_converted_to_invoice(invoice_id, invoice_number.clone())?;
        self.repository.save(&quote).await?;
        SalesStockService::consume(
            &allocations,
            "INVOICE",
            invoice_id,
            &invoice_number,
            "Factura confirmada",
        )
        .await?;
        NotificationService::notify_customer(
            customer_id,
            "QUOTE_CONVERTED_TO_INVOICE",
            "QUOTE",
            quote_id,
            vec![invoice_number.clone()],
        )
        .await?;

        Ok(QuoteConvertedToInvoiceResponse {
            quote_id,
            quote_number,
            invoice_id,
            invoice_number,
        })
    }
}
