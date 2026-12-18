use crate::features::finance::treasury::payables::application::dto::response::supplier_debt_list_response::SupplierDebtListResponse;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column};

pub struct AccountsPayablePdfGenerator;

impl AccountsPayablePdfGenerator {
    pub fn generate(rows: &[SupplierDebtListResponse], date: &str) -> Vec<u8> {
        let columns = vec![
            Column::new(
                messages::text("finance.treasury.payables.reports.supplier"),
                4.0,
                Align::Left,
            ),
            Column::new(
                messages::text("finance.treasury.payables.reports.taxId"),
                2.5,
                Align::Center,
            ),
            Column::new(
                messages::text("finance.treasury.payables.reports.creditLimit"),
                2.5,
                Align::Right,
            ),
            Column::new(
                messages::text("finance.treasury.payables.reports.debt"),
                2.5,
                Align::Right,
            ),
            Column::new(
                messages::text("finance.treasury.payables.reports.availableCredit"),
                2.5,
                Align::Right,
            ),
            Column::new(
                messages::text("finance.treasury.payables.reports.dueDate"),
                2.5,
                Align::Center,
            ),
        ];
        let mut total = 0.0f64;
        let data: Vec<Vec<String>> = rows
            .iter()
            .map(|row| {
                total += row.total_debt;
                vec![
                    row.supplier_name.clone(),
                    if row.supplier_rif.trim().is_empty() {
                        String::new()
                    } else {
                        row.supplier_rif.clone()
                    },
                    format!("${}", messages::decimal_es(row.credit_limit, 2)),
                    format!("${}", messages::decimal_es(row.total_debt, 2)),
                    format!("${}", messages::decimal_es(row.available_credit, 2)),
                    row.oldest_due_date
                        .as_deref()
                        .map(messages::date_dd_mm_yyyy)
                        .unwrap_or_else(|| "-".to_owned()),
                ]
            })
            .collect();
        let subtitle = format!(
            "{}{}",
            messages::text("finance.treasury.payables.reports.date"),
            messages::date_dd_mm_yyyy(date)
        );
        let trailing = vec![format!(
            "{}{}",
            messages::text("finance.treasury.payables.reports.totalPayable"),
            messages::decimal_es(total, 2)
        )];
        pdf::render_table(
            messages::text("finance.treasury.payables.reports.accountsPayable"),
            Some(&subtitle),
            &columns,
            &data,
            &trailing,
        )
    }
}
