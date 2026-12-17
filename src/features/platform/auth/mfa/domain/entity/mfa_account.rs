#[derive(Debug, Clone)]
pub struct MfaAccount {
    pub subject_id: String,
    pub enabled: bool,
    pub secret: Option<String>,
    pub setup_expires_at: Option<i64>,
    pub last_step: i64,
    pub recovery_hashes: Vec<String>,
    pub challenge_hash: Option<String>,
    pub challenge_expires_at: Option<i64>,
    pub failures: i32,
    pub locked_until: Option<i64>,
}

impl MfaAccount {
    pub fn new(subject_id: String) -> Self {
        Self {
            subject_id,
            enabled: false,
            secret: None,
            setup_expires_at: None,
            last_step: -1,
            recovery_hashes: Vec::new(),
            challenge_hash: None,
            challenge_expires_at: None,
            failures: 0,
            locked_until: None,
        }
    }
}
