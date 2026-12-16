use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, db::FromRow)]
pub struct ProductRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub category_name: String,
    pub active: bool,
    pub photo: Option<String>,
    pub price: Decimal,
    pub available_stock: Decimal,
}

#[derive(Debug, db::FromRow)]
pub struct ProductOrderRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub category_id: Option<Uuid>,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
}
