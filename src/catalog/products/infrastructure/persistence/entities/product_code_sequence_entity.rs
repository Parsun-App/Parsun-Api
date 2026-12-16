use laravel::db;

#[derive(Debug, Clone, db::FromRow)]
pub struct ProductCodeSequenceEntity {
    pub id: i64,
}
