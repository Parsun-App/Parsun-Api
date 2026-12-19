#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct CashClosingQuery {
    pub date: Option<String>,
}
