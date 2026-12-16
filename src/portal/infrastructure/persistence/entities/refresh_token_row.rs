use laravel::db;
use uuid::Uuid;

#[derive(Debug, db::FromRow)]
pub struct RefreshTokenRow {
    pub subject_id: Uuid,
    pub subject_type: String,
    pub valid: bool,
}
