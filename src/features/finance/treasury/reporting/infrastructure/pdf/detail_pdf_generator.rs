use crate::features::finance::treasury::reporting::application::dto::model::cash_closing_data::{
    CashClosingReportData, CashClosingRow, CashClosingSection, CashClosingSectionKind,
};
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, TableSection};

pub struct CashClosingDetailPdfGenerator;

impl CashClosingDetailPdfGenerator {
    pub fn generate(data: &CashClosingReportData) -> Vec<u8> {
        let method_count = data.columns.len();
        let mut columns = vec![
            Column::new(
                messages::text("finance.treasury.cash_closing.reports.issueDate"),
                1.4,
                Align::Center,
            ),
            Column::new(
                messages::text("finance.treasury.cash_closing.reports.documentType"),
                0.9,
                Align::Center,
            ),
            Column::new(
                messages::text("finance.treasury.cash_closing.reports.document"),
                1.8,
                Align::Left,
            ),
            Column::new(
                messages::text("finance.treasury.cash_closing.reports.totalOperation"),
                1.5,
                Align::Right,
            ),
        ];
        for method in &data.columns {
            columns.push(Column::new(&method.label, 1.4, Align::Right));
        }
        columns.push(Column::new(
            messages::text("finance.treasury.cash_closing.reports.balanceApplied"),
            1.7,
            Align::Right,
        ));
        columns.push(Column::new(
            messages::text("finance.treasury.cash_closing.reports.creditNoteApplied"),
            1.7,
            Align::Right,
        ));
        columns.push(Column::new(
            messages::text("finance.treasury.cash_closing.reports.customer"),
            3.5,
            Align::Left,
        ));

        let sections = vec![
            build_section(&data.sales, method_count),
            build_section(&data.receivables, method_count),
        ];
        let subtitle = format!(
            "{}{}",
            messages::text("finance.treasury.cash_closing.reports.dateLabel"),
            messages::date_dd_mm_yyyy(&data.date)
        );
        let trailing = vec![format!(
            "{} $ {}",
            messages::text("finance.treasury.cash_closing.reports.grandTotal"),
            messages::decimal_es(data.grand_total, 2)
        )];
        pdf::render_sectioned_table(
            messages::text("finance.treasury.cash_closing.reports.detailTitle"),
            Some(&subtitle),
            &columns,
            &sections,
            &trailing,
        )
    }
}

fn build_section(section: &CashClosingSection, method_count: usize) -> TableSection {
    let rows: Vec<Vec<String>> = section.rows.iter().map(|row| format_row(row, method_count)).collect();
    let mut total = vec![String::new(); 7 + method_count];
    total[2] = messages::text("finance.treasury.cash_closing.reports.total").to_owned();
    total[3] = money(section.total_operation);
    for (index, amount) in section.method_totals.iter().enumerate() {
        total[4 + index] = money(*amount);
    }
    total[4 + method_count] = money(section.total_balance_applied);
    total[5 + method_count] = money(section.total_credit_note_applied);
    let title = match section.kind {
        CashClosingSectionKind::Sales => messages::text("finance.treasury.cash_closing.reports.salesSection"),
        CashClosingSectionKind::Receivables => {
            messages::text("finance.treasury.cash_closing.reports.receivablesSection")
        }
    };
    TableSection {
        title: title.to_owned(),
        rows,
        total: Some(total),
    }
}

fn format_row(row: &CashClosingRow, method_count: usize) -> Vec<String> {
    let mut values = Vec::with_capacity(7 + method_count);
    values.push(messages::date_dd_mm_yyyy(&row.date));
    values.push(row.document_type.clone());
    values.push(row.document_number.clone());
    values.push(money(row.total_operation));
    for index in 0..method_count {
        values.push(money(row.method_amounts.get(index).copied().unwrap_or(0.0)));
    }
    values.push(money(row.balance_applied));
    values.push(money(row.credit_note_applied));
    values.push(row.customer_name.clone());
    values
}

fn money(value: f64) -> String {
    format!("$ {}", messages::decimal_es(value, 2))
}
