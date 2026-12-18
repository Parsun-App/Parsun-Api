use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[laravel::query]
pub struct PeriodQuery {
    pub period: Option<String>,
}

#[laravel::query]
pub struct LimitQuery {
    pub limit: Option<i64>,
}

#[laravel::query]
pub struct ScopeQuery {
    pub scope: Option<String>,
}
