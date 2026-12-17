use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct UnreadCountResponse {
    pub count: i64,
}
