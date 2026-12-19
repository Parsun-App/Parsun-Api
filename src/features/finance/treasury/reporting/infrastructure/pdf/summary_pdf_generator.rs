use crate::features::finance::treasury::reporting::application::dto::model::cash_closing_data::CashClosingReportData;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, DocBlock, DocumentSpec, InfoItem};

pub struct CashClosingSummaryPdfGenerator;

impl CashClosingSummaryPdfGenerator {
    pub fn generate(data: &CashClosingReportData) -> Vec<u8> {
        let summary = &data.summary;
        let metric_columns = vec![
            Column::new(
                messages::text("finance.treasury.cash_closing.reports.concept"),
                3.5,
                Align::Left,
            ),
            Column::new(
                messages::text("finance.treasury.cash_closing.reports.total"),
                1.5,
                Align::Right,
            ),
        ];
        let metric_rows = vec![
            metric_row("totalInvoices", summary.total_invoices),
            metric_row("totalReturns", summary.total_returns),
            metric_row("totalSales", summary.total_sales),
            metric_row("incomeSales", summary.total_income_sales),
            metric_row("incomeCollections", summary.total_income_collections),
            metric_row("totalIncome", summary.total_income),
            metric_row("balanceAppliedSales", summary.total_balance_applied_sales),
            metric_row("balanceAppliedCollections", summary.total_balance_applied_collections),
            metric_row("totalBalanceApplied", summary.total_balance_applied),
            metric_row("creditNotesApplied", summary.total_credit_notes),
            metric_row("thirdParty", summary.total_third_party),
            metric_row("incomeNetThirdParty", summary.total_income_net_third_party),
        ];

        let payment_rows: Vec<Vec<String>> = data
            .columns
            .iter()
            .enumerate()
            .map(|(index, column)| {
                vec![
                    column.label.clone(),
                    money(summary.method_totals.get(index).copied().unwrap_or(0.0)),
                ]
            })
            .collect();

        let count_columns = vec![
            Column::new(
                messages::text("finance.treasury.cash_closing.reports.concept"),
                3.5,
                Align::Left,
            ),
            Column::new(
                messages::text("finance.treasury.cash_closing.reports.total"),
                1.5,
                Align::Right,
            ),
        ];
        let count_rows = vec![
            vec![
                messages::text("finance.treasury.cash_closing.reports.invoiceCount").to_owned(),
                summary.invoice_count.to_string(),
            ],
            vec![
                messages::text("finance.treasury.cash_closing.reports.returnCount").to_owned(),
                summary.return_count.to_string(),
            ],
            vec![
                messages::text("finance.treasury.cash_closing.reports.paymentCount").to_owned(),
                summary.payment_count.to_string(),
            ],
            vec![
                messages::text("finance.treasury.cash_closing.reports.advanceCount").to_owned(),
                summary.advance_count.to_string(),
            ],
            vec![
                messages::text("finance.treasury.cash_closing.reports.creditNoteCount").to_owned(),
                summary.credit_note_count.to_string(),
            ],
        ];

        let blocks = vec![
            DocBlock::SectionTitle(messages::text("finance.treasury.cash_closing.reports.summarySection").to_owned()),
            DocBlock::Table {
                columns: metric_columns,
                rows: metric_rows,
            },
            DocBlock::Totals(vec![InfoItem::new(
                messages::text("finance.treasury.cash_closing.reports.creditBalance"),
                money(summary.total_credit_balance),
            )]),
            DocBlock::SectionTitle(messages::text("finance.treasury.cash_closing.reports.cashForms").to_owned()),
            DocBlock::Table {
                columns: vec![
                    Column::new(
                        messages::text("finance.treasury.cash_closing.reports.paymentMethod"),
                        3.5,
                        Align::Left,
                    ),
                    Column::new(
                        messages::text("finance.treasury.cash_closing.reports.total"),
                        1.5,
                        Align::Right,
                    ),
                ],
                rows: payment_rows,
            },
            DocBlock::Totals(vec![InfoItem::new(
                messages::text("finance.treasury.cash_closing.reports.totalInDollars"),
                money(summary.total_in_dollars),
            )]),
            DocBlock::SectionTitle(messages::text("finance.treasury.cash_closing.reports.counts").to_owned()),
            DocBlock::Table {
                columns: count_columns,
                rows: count_rows,
            },
        ];

        let subtitle = format!(
            "{}{}",
            messages::text("finance.treasury.cash_closing.reports.dateLabel"),
            messages::date_dd_mm_yyyy(&data.date)
        );
        let spec = DocumentSpec {
            right_title: messages::text("finance.treasury.cash_closing.reports.summaryTitle").to_owned(),
            right_subtitle: subtitle,
            right_extra: Vec::new(),
            blocks,
        };
        pdf::render_document(&spec)
    }
}

fn metric_row(key: &str, value: f64) -> Vec<String> {
    vec![
        messages::text(&format!("finance.treasury.cash_closing.reports.{key}")).to_owned(),
        money(value),
    ]
}

fn money(value: f64) -> String {
    format!("$ {}", messages::decimal_es(value, 2))
}
