use uuid::Uuid;

#[derive(Debug, laravel::db::FromRow)]
pub struct SupplierPaymentNumberSequenceEntity {
    pub year: i32,
    pub next_value: i32,
    #[allow(dead_code)]
    pub company_id: Option<Uuid>,
}
