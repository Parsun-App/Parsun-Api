use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::platform::auth::authentication::application::services::auth_service;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::sales::orders::application::convert_to_invoice::request::convert_to_invoice_request::ConvertToInvoiceRequest;
use crate::features::sales::orders::application::convert_to_invoice::response::convert_to_invoice_response::ConvertToInvoiceResponse;
use crate::features::sales::orders::domain::{exceptions::OrderError, repository::order_repository::OrderRepository};
use crate::features::sales::shared::invoice_payments::apply_convert_invoice_payment;

pub struct ConvertToInvoiceUseCase<R: OrderRepository> {
    repository: R,
}

impl<R: OrderRepository> ConvertToInvoiceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        order_id: Uuid,
        request: ConvertToInvoiceRequest,
        authenticated_user_id: Uuid,
    ) -> Result<ConvertToInvoiceResponse, OrderError> {
        let mut order = self
            .repository
            .find_by_id(order_id)
            .await?
            .ok_or(OrderError::NotFound(order_id))?;
        if order.status() != "CONFIRMED" {
            return Err(OrderError::InvalidState("Only CONFIRMED orders can be invoiced".into()));
        }
        let payment_type = request
            .payment_type
            .filter(|value| value == "CASH" || value == "CREDIT")
            .ok_or_else(|| OrderError::Validation("Payment type is required".into()))?;
        if let Some(password) = request
            .confirmation_password
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            auth_service::verify_password(authenticated_user_id, password)
                .await
                .map_err(|error| OrderError::Validation(error.to_string()))?;
        }

        let actor_name: Option<String> =
            db::query!("SELECT first_name || ' ' || last_name FROM users WHERE id = {authenticated_user_id}")
                .scalar::<String>()
                .await?;
        let actor_name = actor_name.unwrap_or_else(|| "User".into());

        let customer_id = order.customer_id();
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
        let sequence = next.unwrap_or(1);
        let invoice_number = format!("INV-{year}-{sequence:05}");
        let invoice_id = Uuid::new_v4();
        let status = if payment_type == "CASH" {
            "PAID"
        } else {
            "PENDING_PAYMENT"
        };
        let order_number = order.order_number().to_owned();
        let customer_name = order.customer_name().to_owned();
        let customer_rif = order.customer_rif().to_owned();
        let subtotal = order.subtotal();

        db::query!(
            "INSERT INTO invoices (id, invoice_number, order_id, order_number, customer_id,
                                   customer_name, customer_rif, created_by, created_by_name, status,
                                   payment_type, subtotal, issue_date, due_date)
             VALUES ({invoice_id}, {invoice_number}, {order_id}, {order_number}, {customer_id},
                     {customer_name}, {customer_rif}, {authenticated_user_id}, {actor_name}, {status},
                     {payment_type}, {subtotal}::numeric, {issue_date}::date, {due_date}::date)"
        )
        .insert()
        .await?;

        for line in order.lines() {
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
                let allocated = allocation.allocated();
                db::query!(
                    "INSERT INTO invoice_line_allocations (id, invoice_line_id, warehouse_id, allocated)
                     VALUES ({allocation_id}, {invoice_line_id}, {warehouse_id}, {allocated}::numeric)"
                )
                .insert()
                .await?;
            }
        }

        db::query!(
            "INSERT INTO invoice_order_links (invoice_id, order_id) VALUES ({invoice_id}, {order_id})
             ON CONFLICT (invoice_id, order_id) DO NOTHING"
        )
        .insert()
        .await?;

        let order_payments: Vec<(Uuid, Decimal)> = {
            #[derive(Debug, db::FromRow)]
            struct OrderPaymentRow {
                id: Uuid,
                amount: Decimal,
            }
            let rows: Vec<OrderPaymentRow> = db::query!(
                "SELECT id, amount FROM payments
                 WHERE target_order_id = {order_id} AND status = 'APPLIED'
                 ORDER BY created_at ASC, id ASC"
            )
            .select_as()
            .await?;
            rows.into_iter().map(|row| (row.id, row.amount)).collect()
        };
        let subtotal_decimal: Decimal = subtotal
            .to_string()
            .parse::<Decimal>()
            .unwrap_or_else(|_| Decimal::from(0));
        let mut remaining_invoice_amount = subtotal_decimal.clone();
        for (payment_id, payment_amount) in order_payments {
            if remaining_invoice_amount <= Decimal::from(0) {
                break;
            }
            let allocation_amount = if payment_amount > remaining_invoice_amount {
                remaining_invoice_amount.clone()
            } else {
                payment_amount.clone()
            };
            let allocation_id = Uuid::new_v4();
            db::query!(
                "INSERT INTO payment_allocations (id, payment_id, invoice_id, allocated_amount, created_at)
                 VALUES ({allocation_id}, {payment_id}, {invoice_id}, {allocation_amount}, CURRENT_TIMESTAMP)
                 ON CONFLICT DO NOTHING"
            )
            .insert()
            .await?;
            remaining_invoice_amount = remaining_invoice_amount - allocation_amount;
        }
        if payment_type == "CREDIT" && remaining_invoice_amount <= Decimal::from(0) {
            db::query!("UPDATE invoices SET status = 'PAID' WHERE id = {invoice_id}")
                .update()
                .await?;
        } else if payment_type == "CREDIT" && remaining_invoice_amount < subtotal_decimal {
            db::query!("UPDATE invoices SET status = 'PARTIALLY_PAID' WHERE id = {invoice_id}")
                .update()
                .await?;
        }

        apply_convert_invoice_payment(
            invoice_id,
            &invoice_number,
            &issue_date,
            authenticated_user_id,
            &actor_name,
            request.use_balance,
            request.balance_amount,
            request.payment_splits,
            remaining_invoice_amount.clone(),
        )
        .await
        .map_err(OrderError::Validation)?;

        order.mark_as_invoiced(invoice_id, invoice_number.clone())?;
        self.repository.save(&order).await?;
        NotificationService::notify_customer(
            customer_id,
            "ORDER_CONVERTED_TO_INVOICE",
            "ORDER",
            order_id,
            vec![invoice_number.clone()],
        )
        .await?;

        Ok(ConvertToInvoiceResponse {
            order_id,
            order_number,
            order_status: order.status().to_owned(),
            invoice_id,
            invoice_number,
        })
    }
}
