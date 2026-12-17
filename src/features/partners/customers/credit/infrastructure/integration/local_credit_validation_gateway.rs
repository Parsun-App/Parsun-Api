use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::shared::infrastructure::numeric::decimal_json;
use crate::features::partners::customers::credit::application::dto::response::credit_status_response::CreditStatusResponse;
use crate::features::partners::customers::credit::application::dto::response::overdue_invoice_response::OverdueInvoiceResponse;
use crate::features::partners::customers::credit::application::exceptions::credit_limit_exceeded_exception::CreditError;
use crate::features::partners::customers::credit::application::ports::r#out::credit_validation_gateway::CreditValidationGateway;

#[derive(Debug, db::FromRow)]
struct CreditCustomerRow {
    id: Uuid,
    legal_name: String,
    rif: String,
    credit_limit: Decimal,
    customer_balance: Decimal,
}

#[derive(Debug, db::FromRow)]
struct InvoiceRow {
    id: Uuid,
    number: String,
    subtotal: Decimal,
    returned_total: Decimal,
    credit_total: Decimal,
    debit_total: Decimal,
    allocated_total: Decimal,
    due_date: String,
    days_overdue: Option<i32>,
}

impl InvoiceRow {
    fn total(&self) -> Decimal {
        self.subtotal.clone()
            - self.returned_total.clone()
            - self.credit_total.clone()
            + self.debit_total.clone()
    }
}

#[derive(Clone, Default)]
pub struct LocalCreditValidationGateway;

impl LocalCreditValidationGateway {
    pub fn new() -> Self {
        Self
    }
}

impl CreditValidationGateway for LocalCreditValidationGateway {
    async fn get_credit_status(&self, customer_id: Uuid) -> Result<CreditStatusResponse, CreditError> {
        let customer: Option<CreditCustomerRow> = db::query!(
            "SELECT c.id, c.legal_name, c.rif, c.credit_limit, \
                    COALESCE(b.total_balance, 0) AS customer_balance \
             FROM customers c LEFT JOIN customer_balances b ON b.customer_id = c.id \
             WHERE c.id = {customer_id}"
        )
        .select_one_as()
        .await?;
        let Some(customer) = customer else {
            return Err(CreditError::CustomerNotFound(customer_id.to_string()));
        };

        let rows: Vec<InvoiceRow> = db::query!(
            "SELECT i.id, i.invoice_number AS number, \
                    COALESCE(i.subtotal, 0) AS subtotal, \
                    COALESCE(i.returned_total, 0) AS returned_total, \
                    COALESCE(cn.credit_total, 0) AS credit_total, \
                    COALESCE(dn.debit_total, 0) AS debit_total, \
                    COALESCE(pa.allocated_total, 0) AS allocated_total, \
                    to_char(i.due_date, 'YYYY-MM-DD') AS due_date, \
                    CASE WHEN i.due_date < CURRENT_DATE THEN (CURRENT_DATE - i.due_date) ELSE NULL END AS days_overdue \
             FROM invoices i \
             LEFT JOIN (SELECT invoice_id, SUM(amount) AS credit_total FROM credit_notes GROUP BY invoice_id) cn ON cn.invoice_id = i.id \
             LEFT JOIN (SELECT invoice_id, SUM(amount) AS debit_total FROM debit_notes GROUP BY invoice_id) dn ON dn.invoice_id = i.id \
             LEFT JOIN (SELECT pa.invoice_id, SUM(pa.allocated_amount) AS allocated_total FROM payment_allocations pa JOIN payments p ON p.id = pa.payment_id WHERE p.status <> 'CANCELLED' GROUP BY pa.invoice_id) pa ON pa.invoice_id = i.id \
             WHERE i.customer_id = {customer_id} AND i.status IN ('PENDING_PAYMENT', 'PARTIALLY_PAID')"
        )
        .select_as()
        .await?;

        let mut invoice_total = Decimal::from(0i64);
        let mut applied_total = Decimal::from(0i64);
        let mut overdue_invoices = Vec::new();
        for row in rows {
            let total = row.total();
            invoice_total = invoice_total + total.clone();
            applied_total = applied_total + row.allocated_total.clone();
            if let Some(days) = row.days_overdue {
                overdue_invoices.push(OverdueInvoiceResponse {
                    invoice_number: row.number,
                    amount: decimal_json(&total),
                    due_date: row.due_date,
                    days_overdue: days,
                });
            }
        }
        let pending_balance = invoice_total - applied_total;
        let available_raw = customer.credit_limit.clone()
            + customer.customer_balance.clone()
            - pending_balance.clone();
        let available_credit = if available_raw < Decimal::from(0i64) {
            Decimal::from(0i64)
        } else {
            available_raw
        };
        let has_overdue = !overdue_invoices.is_empty();
        let can_create_credit_invoice = !has_overdue;
        Ok(CreditStatusResponse {
            customer_id: customer.id,
            customer_name: customer.legal_name,
            customer_rif: customer.rif,
            credit_limit: decimal_json(&customer.credit_limit),
            pending_balance: decimal_json(&pending_balance),
            customer_balance: decimal_json(&customer.customer_balance),
            available_credit: decimal_json(&available_credit),
            overdue_invoices,
            has_overdue,
            can_create_credit_invoice,
        })
    }

    async fn find_all_overdue_invoices(&self) -> Result<Vec<OverdueInvoiceResponse>, CreditError> {
        let rows: Vec<InvoiceRow> = db::query!(
            "SELECT i.id, i.invoice_number AS number, \
                    COALESCE(i.subtotal, 0) AS subtotal, \
                    COALESCE(i.returned_total, 0) AS returned_total, \
                    COALESCE(cn.credit_total, 0) AS credit_total, \
                    COALESCE(dn.debit_total, 0) AS debit_total, \
                    COALESCE(pa.allocated_total, 0) AS allocated_total, \
                    to_char(i.due_date, 'YYYY-MM-DD') AS due_date, \
                    (CURRENT_DATE - i.due_date) AS days_overdue \
             FROM invoices i \
             LEFT JOIN (SELECT invoice_id, SUM(amount) AS credit_total FROM credit_notes GROUP BY invoice_id) cn ON cn.invoice_id = i.id \
             LEFT JOIN (SELECT invoice_id, SUM(amount) AS debit_total FROM debit_notes GROUP BY invoice_id) dn ON dn.invoice_id = i.id \
             LEFT JOIN (SELECT pa.invoice_id, SUM(pa.allocated_amount) AS allocated_total FROM payment_allocations pa JOIN payments p ON p.id = pa.payment_id WHERE p.status <> 'CANCELLED' GROUP BY pa.invoice_id) pa ON pa.invoice_id = i.id \
             WHERE i.status IN ('PENDING_PAYMENT', 'PARTIALLY_PAID') AND i.due_date < CURRENT_DATE \
             ORDER BY i.due_date ASC, i.invoice_number ASC"
        )
        .select_as()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let total = row.total();
                OverdueInvoiceResponse {
                    invoice_number: row.number,
                    amount: decimal_json(&total),
                    due_date: row.due_date,
                    days_overdue: row.days_overdue.unwrap_or(0),
                }
            })
            .collect())
    }
}
