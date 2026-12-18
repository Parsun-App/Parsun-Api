#[derive(Debug, Clone)]
pub struct SalesReportRow {
    pub group_label: String,
    pub invoice_count: String,
    pub quantity: String,
    pub total: String,
}

#[derive(Debug, Clone)]
pub struct TopProductReportRow {
    pub code: Option<String>,
    pub name: String,
    pub invoice_count: String,
    pub stock_quantity: String,
    pub quantity: String,
    pub returned_quantity: String,
    pub gross_total: String,
    pub returns: String,
}
