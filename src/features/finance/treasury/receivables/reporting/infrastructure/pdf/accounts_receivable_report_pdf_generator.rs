use laravel::numeric::Decimal;

use crate::features::finance::treasury::receivables::application::ports::out::model::accounts_receivable_row::AccountsReceivableRow;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column};

pub struct AccountsReceivableReportPdfGenerator;

fn money(value: &Decimal) -> String {
    format!("$ {}", messages::decimal_es(value.to_f64().unwrap_or(0.0), 2))
}

impl AccountsReceivableReportPdfGenerator {
    pub fn generate(
        rows: &[AccountsReceivableRow],
        total_receivable: &Decimal,
        not_yet_due: &Decimal,
        overdue: &Decimal,
        customers_exceeded_credit: i32,
        date_from: Option<&str>,
        date_to: Option<&str>,
    ) -> Vec<u8> {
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
                messages::text("finance.treasury.receivables.reports.creditLimit"),
                2.5,
                Align::Right,
            ),
            Column::new(
                messages::text("finance.treasury.receivables.reports.outstandingBalance"),
                2.5,
                Align::Right,
            ),
            Column::new(
                messages::text("finance.treasury.receivables.reports.available"),
                2.5,
                Align::Right,
            ),
            Column::new("0-30", 2.0, Align::Right),
            Column::new("31-60", 2.0, Align::Right),
            Column::new("61-90", 2.0, Align::Right),
            Column::new("91-120", 2.0, Align::Right),
            Column::new("120+", 2.0, Align::Right),
        ];
        let data: Vec<Vec<String>> = rows
            .iter()
            .map(|row| {
                vec![
                    row.customer_name.clone(),
                    if row.rif.trim().is_empty() {
                        "-".to_owned()
                    } else {
                        row.rif.clone()
                    },
                    money(&row.credit_limit),
                    money(&row.pending_balance),
                    money(&row.available_credit),
                    money(&row.age0_30),
                    money(&row.age31_60),
                    money(&row.age61_90),
                    money(&row.age91_120),
                    money(&row.age120_plus),
                ]
            })
            .collect();
        let mut trailing = vec![
            format!(
                "{} {}",
                messages::text("finance.treasury.receivables.reports.totalAccountsReceivable"),
                money(total_receivable)
            ),
            format!(
                "{} {}",
                messages::text("finance.treasury.receivables.reports.notYetDue"),
                money(not_yet_due)
            ),
            format!(
                "{} {}",
                messages::text("finance.treasury.receivables.reports.overdue"),
                money(overdue)
            ),
            format!(
                "{} {}",
                messages::text("finance.treasury.receivables.reports.customersOverCreditLimit"),
                customers_exceeded_credit
            ),
        ];
        let period = if date_from.is_some() || date_to.is_some() {
            let from = date_from
                .map(messages::date_dd_mm_yyyy)
                .unwrap_or_else(|| "-".to_owned());
            let to = date_to.map(messages::date_dd_mm_yyyy).unwrap_or_else(|| "-".to_owned());
            format!(
                " | {}{} - {}",
                messages::text("finance.treasury.receivables.reports.period"),
                from,
                to
            )
        } else {
            String::new()
        };
        let subtitle = format!(
            "{}{}{}",
            messages::text("finance.treasury.receivables.reports.date"),
            messages::today_dd_mm_yyyy(),
            period
        );
        trailing.truncate(4);
        pdf::render_table(
            messages::text("finance.treasury.receivables.reports.accountsReceivable"),
            Some(&subtitle),
            &columns,
            &data,
            &trailing,
        )
    }
}
