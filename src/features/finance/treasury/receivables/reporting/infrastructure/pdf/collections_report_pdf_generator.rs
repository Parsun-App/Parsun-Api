use laravel::db;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column};

pub struct CollectionsReportPdfGenerator;

#[derive(Debug, db::FromRow)]
struct OverdueRow {
    customer_name: String,
    rif: String,
    invoice_number: String,
    due_date: String,
    days_overdue: i32,
    pending_balance: String,
}

impl CollectionsReportPdfGenerator {
    pub async fn generate(customer_id: Option<Uuid>, aging_from: Option<String>) -> FinanceResult<Vec<u8>> {
        let rows: Vec<OverdueRow> = db::query!(
            "SELECT c.legal_name AS customer_name,
                    c.rif,
                    i.invoice_number,
                    i.due_date::text AS due_date,
                    (CURRENT_DATE - i.due_date)::int AS days_overdue,
                    (i.subtotal - COALESCE(i.returned_total, 0))::text AS pending_balance
             FROM invoices i
             JOIN customers c ON c.id = i.customer_id
             WHERE i.status = 'PENDING_PAYMENT'
               AND i.due_date < CURRENT_DATE
               AND ({customer_id}::uuid IS NULL OR c.id = {customer_id}::uuid)
               AND ({aging_from}::text IS NULL OR i.due_date >= {aging_from}::date)
             ORDER BY i.due_date ASC
             LIMIT 2000"
        )
        .select_as::<OverdueRow>()
        .await
        .map_err(|error| FinanceError::Infrastructure(error.to_string()))?;
        let columns = vec![
            Column::new(
                messages::text("finance.treasury.receivables.reports.customer"),
                4.0,
                Align::Left,
            ),
            Column::new(
                messages::text("finance.treasury.receivables.reports.taxId"),
                2.5,
                Align::Center,
            ),
            Column::new(
                messages::text("finance.treasury.receivables.reports.invoiceNo"),
                2.5,
                Align::Center,
            ),
            Column::new(
                messages::text("finance.treasury.receivables.reports.dueDate"),
                2.5,
                Align::Center,
            ),
            Column::new(
                messages::text("finance.treasury.receivables.reports.daysOverdue"),
                2.0,
                Align::Center,
            ),
            Column::new(
                messages::text("finance.treasury.receivables.reports.outstandingBalance"),
                2.5,
                Align::Right,
            ),
        ];
        let mut total_overdue = 0.0f64;
        let (mut b0, mut b31, mut b61, mut b91, mut b120) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
        let data: Vec<Vec<String>> = rows
            .iter()
            .map(|row| {
                let amount = row.pending_balance.parse::<f64>().unwrap_or(0.0);
                total_overdue += amount;
                match row.days_overdue {
                    0..=30 => b0 += amount,
                    31..=60 => b31 += amount,
                    61..=90 => b61 += amount,
                    91..=120 => b91 += amount,
                    _ => b120 += amount,
                }
                vec![
                    row.customer_name.clone(),
                    if row.rif.trim().is_empty() {
                        "-".to_owned()
                    } else {
                        row.rif.clone()
                    },
                    row.invoice_number.clone(),
                    messages::date_dd_mm_yyyy(&row.due_date),
                    row.days_overdue.to_string(),
                    format!("$ {}", messages::decimal_es(amount, 2)),
                ]
            })
            .collect();
        let trailing = vec![
            format!(
                "{}{}",
                messages::text("finance.treasury.receivables.reports.totalOverdueInvoices"),
                rows.len()
            ),
            format!(
                "{} $ {}",
                messages::text("finance.treasury.receivables.reports.totalOverdueAmount"),
                messages::decimal_es(total_overdue, 2)
            ),
            format!(
                "{} $ {}",
                messages::text("finance.treasury.receivables.reports.030Days"),
                messages::decimal_es(b0, 2)
            ),
            format!(
                "{} $ {}",
                messages::text("finance.treasury.receivables.reports.3160Days"),
                messages::decimal_es(b31, 2)
            ),
            format!(
                "{} $ {}",
                messages::text("finance.treasury.receivables.reports.6190Days"),
                messages::decimal_es(b61, 2)
            ),
            format!(
                "{} $ {}",
                messages::text("finance.treasury.receivables.reports.91120Days"),
                messages::decimal_es(b91, 2)
            ),
            format!(
                "{} $ {}",
                messages::text("finance.treasury.receivables.reports.120Days"),
                messages::decimal_es(b120, 2)
            ),
        ];
        let subtitle = format!(
            "{}{}",
            messages::text("finance.treasury.receivables.reports.date"),
            messages::today_dd_mm_yyyy()
        );
        Ok(pdf::render_table(
            messages::text("finance.treasury.receivables.reports.collectionsReport"),
            Some(&subtitle),
            &columns,
            &data,
            &trailing,
        ))
    }
}
