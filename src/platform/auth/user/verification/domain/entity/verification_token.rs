use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct VerificationToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: String,
    pub expired: bool,
    pub used: bool,
}
