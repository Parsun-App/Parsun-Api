use laravel::db;

use crate::features::platform::auth::mfa::application::ports::out::mfa_store::MfaStore;
use crate::features::platform::auth::mfa::domain::entity::mfa_account::MfaAccount;

#[derive(Debug, db::FromRow)]
struct MfaRow {
    subject_id: String,
    enabled: bool,
    secret: Option<String>,
    setup_expires_at: Option<i64>,
    last_step: i64,
    recovery_hashes: Option<String>,
    challenge_hash: Option<String>,
    challenge_expires_at: Option<i64>,
    failures: i32,
    locked_until: Option<i64>,
}

impl MfaRow {
    fn into_domain(self) -> MfaAccount {
        MfaAccount {
            subject_id: self.subject_id,
            enabled: self.enabled,
            secret: self.secret,
            setup_expires_at: self.setup_expires_at,
            last_step: self.last_step,
            recovery_hashes: self
                .recovery_hashes
                .filter(|value| !value.is_empty())
                .map(|value| value.split(',').map(str::to_owned).collect())
                .unwrap_or_default(),
            challenge_hash: self.challenge_hash,
            challenge_expires_at: self.challenge_expires_at,
            failures: self.failures,
            locked_until: self.locked_until,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PostgresMfaStore;

impl PostgresMfaStore {
    pub fn new() -> Self {
        Self
    }

    async fn select(&self, subject_id: &str) -> laravel::Result<Option<MfaAccount>> {
        let row: Option<MfaRow> = db::query!(
            "SELECT subject_id, enabled, secret,
                    CAST(EXTRACT(EPOCH FROM setup_expires_at) AS bigint) AS setup_expires_at,
                    last_step, recovery_hashes, challenge_hash,
                    CAST(EXTRACT(EPOCH FROM challenge_expires_at) AS bigint) AS challenge_expires_at,
                    failures,
                    CAST(EXTRACT(EPOCH FROM locked_until) AS bigint) AS locked_until
             FROM auth_mfa WHERE subject_id = {subject_id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(MfaRow::into_domain))
    }
}

impl MfaStore for PostgresMfaStore {
    async fn find(&self, subject_id: &str) -> laravel::Result<Option<MfaAccount>> {
        self.select(subject_id).await
    }

    async fn lock(&self, subject_id: &str) -> laravel::Result<MfaAccount> {
        db::query!(
            "INSERT INTO auth_mfa (subject_id) VALUES ({subject_id})
             ON CONFLICT (subject_id) DO NOTHING"
        )
        .insert()
        .await?;
        self.select(subject_id)
            .await?
            .ok_or_else(|| laravel::abort_with(500, "Unable to lock MFA account"))
    }

    async fn lock_by_challenge(&self, challenge_hash: &str) -> laravel::Result<Option<MfaAccount>> {
        let row: Option<MfaRow> = db::query!(
            "SELECT subject_id, enabled, secret,
                    CAST(EXTRACT(EPOCH FROM setup_expires_at) AS bigint) AS setup_expires_at,
                    last_step, recovery_hashes, challenge_hash,
                    CAST(EXTRACT(EPOCH FROM challenge_expires_at) AS bigint) AS challenge_expires_at,
                    failures,
                    CAST(EXTRACT(EPOCH FROM locked_until) AS bigint) AS locked_until
             FROM auth_mfa WHERE challenge_hash = {challenge_hash}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(MfaRow::into_domain))
    }

    async fn save(&self, account: &MfaAccount) -> laravel::Result<()> {
        let subject_id = account.subject_id.clone();
        let enabled = account.enabled;
        let secret = account.secret.clone();
        let setup_expires_at = account.setup_expires_at;
        let last_step = account.last_step;
        let recovery_hashes = if account.recovery_hashes.is_empty() {
            None
        } else {
            Some(account.recovery_hashes.join(","))
        };
        let challenge_hash = account.challenge_hash.clone();
        let challenge_expires_at = account.challenge_expires_at;
        let failures = account.failures;
        let locked_until = account.locked_until;
        db::query!(
            "UPDATE auth_mfa SET
                enabled = {enabled},
                secret = {secret},
                setup_expires_at = CASE WHEN {setup_expires_at}::bigint IS NULL THEN NULL ELSE to_timestamp({setup_expires_at}) END,
                last_step = {last_step},
                recovery_hashes = {recovery_hashes},
                challenge_hash = {challenge_hash},
                challenge_expires_at = CASE WHEN {challenge_expires_at}::bigint IS NULL THEN NULL ELSE to_timestamp({challenge_expires_at}) END,
                failures = {failures},
                locked_until = CASE WHEN {locked_until}::bigint IS NULL THEN NULL ELSE to_timestamp({locked_until}) END
             WHERE subject_id = {subject_id}"
        )
        .update()
        .await?;
        Ok(())
    }
}
