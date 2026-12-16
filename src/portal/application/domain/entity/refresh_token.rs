use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct RefreshToken {
    pub subject_id: Uuid,
    pub subject_type: String,
    pub valid: bool,
}
