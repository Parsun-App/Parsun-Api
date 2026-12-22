use laravel::db;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column};

pub struct PaymentHistoryReportPdfGenerator;

#[derive(Debug, db::FromRow)]
struct PaymentHistoryRow {
    payment_number: String,
    customer_name: String,
    type_label: String,
    method: String,
    amount: String,
    created_at: String,
    status: String,
}

impl PaymentHistoryReportPdfGenerator {
    pub async fn generate(
        date_from: Option<String>,
        date_to: Option<String>,
        customer_id: Option<Uuid>,
        type_filter: Option<String>,
        method: Option<String>,
    ) -> FinanceResult<Vec<u8>> {
        let rows: Vec<PaymentHistoryRow> = db::query!(
            "SELECT p.payment_number,
                    COALESCE(c.legal_name, '-') AS customer_name,
                    CASE WHEN p.is_advance THEN 'ADVANCE' ELSE COALESCE(p.source, '-') END AS type_label,
                    COALESCE(pm.name, '-') AS method,
                    p.amount::text AS amount,
                    to_char(p.created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at,
                    p.status
             FROM payments p
             LEFT JOIN customers c ON c.id = p.customer_id
             LEFT JOIN payment_methods pm ON pm.id = p.payment_method_id
             WHERE ({date_from}::text IS NULL OR p.created_at >= {date_from}::date)
               AND ({date_to}::text IS NULL OR p.created_at < ({date_to}::date + INTERVAL '1 day'))
               AND ({customer_id}::uuid IS NULL OR p.customer_id = {customer_id}::uuid)
               AND ({type_filter}::text IS NULL OR p.source = {type_filter})
               AND ({method}::text IS NULL OR p.payment_method_id::text = {method} OR pm.name ILIKE '%' || {method} || '%')
             ORDER BY p.created_at DESC LIMIT 2000"
        )
        .select_as::<PaymentHistoryRow>()
        .await
        .map_err(|error| crate::features::finance::treasury::shared::error::FinanceError::Infrastructure(error.to_string()))?;
        let columns = vec![
            Column::new(
                messages::text("finance.treasury.payments.reports.paymentNo"),
                2.5,
                Align::Center,
            ),
            Column::new(
                messages::text("finance.treasury.payments.reports.customerLabel"),
                4.0,
                Align::Left,
            ),
            Column::new(
                messages::text("finance.treasury.payments.reports.type"),
                2.0,
                Align::Center,
            ),
            Column::new(
                messages::text("finance.treasury.payments.reports.method"),
                2.0,
                Align::Center,
            ),
            Column::new(
                messages::text("finance.treasury.payments.reports.amount"),
                2.5,
                Align::Right,
            ),
            Column::new(
                messages::text("finance.treasury.payments.reports.dateLabel"),
                3.0,
                Align::Center,
            ),
            Column::new(
                messages::text("finance.treasury.payments.reports.status"),
                2.0,
                Align::Center,
            ),
        ];
        let mut total_amount = 0.0f64;
        let mut advances = 0i64;
        let mut payments_count = 0i64;
        let data: Vec<Vec<String>> = rows
            .iter()
            .map(|row| {
                total_amount += row.amount.parse::<f64>().unwrap_or(0.0);
                if row.type_label.eq_ignore_ascii_case("ADVANCE") {
                    advances += 1;
                } else {
                    payments_count += 1;
                }
                vec![
                    row.payment_number.clone(),
                    row.customer_name.clone(),
                    messages::code(&row.type_label),
                    row.method.clone(),
                    format!(
                        "$ {}",
                        messages::decimal_es(row.amount.parse::<f64>().unwrap_or(0.0), 2)
                    ),
                    messages::datetime_dd_mm_yyyy(&row.created_at),
                    messages::code(&row.status),
                ]
            })
            .collect();
        let mut filters = String::new();
        if let Some(from) = &date_from {
            filters.push_str(&format!(
                "{}{}",
                messages::text("finance.treasury.payments.reports.from"),
                messages::date_dd_mm_yyyy(from)
            ));
        }
        if let Some(to) = &date_to {
            if !filters.is_empty() {
                filters.push_str(" | ");
            }
            filters.push_str(&format!(
                "{}{}",
                messages::text("finance.treasury.payments.reports.to"),
                messages::date_dd_mm_yyyy(to)
            ));
        }
        if let Some(customer) = &customer_id {
            if !filters.is_empty() {
                filters.push_str(" | ");
            }
            filters.push_str(&format!(
                "{}{}",
                messages::text("finance.treasury.payments.reports.customer"),
                customer
            ));
        }
        let subtitle = if filters.is_empty() {
            format!(
                "{}{}",
                messages::text("finance.treasury.payments.reports.date"),
                messages::today_dd_mm_yyyy()
            )
        } else {
            filters
        };
        let trailing = vec![
            format!(
                "{}{}",
                messages::text("finance.treasury.payments.reports.totalPayments"),
                rows.len()
            ),
            format!(
                "{} $ {}",
                messages::text("finance.treasury.payments.reports.totalAmountCollected"),
                messages::decimal_es(total_amount, 2)
            ),
            format!(
                "{}{}",
                messages::text("finance.treasury.payments.reports.payments"),
                payments_count
            ),
            format!(
                "{}{}",
                messages::text("finance.treasury.payments.reports.advances"),
                advances
            ),
        ];
        Ok(pdf::render_table(
            messages::text("finance.treasury.payments.reports.paymentHistory"),
            Some(&subtitle),
            &columns,
            &data,
            &trailing,
        ))
    }
}
