#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CashClosingSectionKind {
    Sales,
    Receivables,
}

#[derive(Debug, Clone)]
pub struct PaymentMethodColumn {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone)]
pub struct CashClosingRow {
    pub date: String,
    pub document_type: String,
    pub document_number: String,
    pub total_operation: f64,
    pub method_amounts: Vec<f64>,
    pub balance_applied: f64,
    pub credit_note_applied: f64,
    pub customer_name: String,
}

#[derive(Debug, Clone)]
pub struct CashClosingSection {
    pub kind: CashClosingSectionKind,
    pub rows: Vec<CashClosingRow>,
    pub total_operation: f64,
    pub method_totals: Vec<f64>,
    pub total_balance_applied: f64,
    pub total_credit_note_applied: f64,
}

#[derive(Debug, Clone, Default)]
pub struct CashClosingSummary {
    pub total_invoices: f64,
    pub total_returns: f64,
    pub total_sales: f64,
    pub total_income_sales: f64,
    pub total_income_collections: f64,
    pub total_income: f64,
    pub total_balance_applied_sales: f64,
    pub total_balance_applied_collections: f64,
    pub total_balance_applied: f64,
    pub total_credit_notes: f64,
    pub total_third_party: f64,
    pub total_income_net_third_party: f64,
    pub total_in_dollars: f64,
    pub total_credit_balance: f64,
    pub invoice_count: i64,
    pub return_count: i64,
    pub payment_count: i64,
    pub advance_count: i64,
    pub credit_note_count: i64,
    pub method_totals: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct CashClosingReportData {
    pub date: String,
    pub columns: Vec<PaymentMethodColumn>,
    pub sales: CashClosingSection,
    pub receivables: CashClosingSection,
    pub grand_total: f64,
    pub summary: CashClosingSummary,
}
