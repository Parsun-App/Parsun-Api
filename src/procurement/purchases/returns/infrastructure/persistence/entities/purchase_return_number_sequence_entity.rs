#[derive(Debug, laravel::db::FromRow)]
pub struct PurchaseReturnNumberSequenceRow {
    pub next_value: i32,
}
