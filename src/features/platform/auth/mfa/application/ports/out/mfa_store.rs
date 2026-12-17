use crate::features::platform::auth::mfa::domain::entity::mfa_account::MfaAccount;

#[allow(async_fn_in_trait)]
pub trait MfaStore {
    async fn find(&self, subject_id: &str) -> laravel::Result<Option<MfaAccount>>;
    async fn lock(&self, subject_id: &str) -> laravel::Result<MfaAccount>;
    async fn lock_by_challenge(&self, challenge_hash: &str) -> laravel::Result<Option<MfaAccount>>;
    async fn save(&self, account: &MfaAccount) -> laravel::Result<()>;
}
