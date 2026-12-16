#[derive(Debug, laravel::db::FromRow)]
pub struct PurchaseNumberSequenceRow {
    pub next_value: i32,
}
