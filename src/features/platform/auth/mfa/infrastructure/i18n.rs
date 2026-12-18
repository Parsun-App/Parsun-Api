use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Invalid MFA code or current password",
            "platform.auth.mfa.errors.invalidMfaCodeOrCurrentPassword",
        ),
        (
            "Invalid or expired MFA challenge",
            "platform.auth.mfa.errors.invalidOrExpiredMfaChallenge",
        ),
        ("MFA is already enabled", "platform.auth.mfa.errors.mfaIsAlreadyEnabled"),
        (
            "MFA setup has expired; start again",
            "platform.auth.mfa.errors.mfaSetupHasExpiredStartAgain",
        ),
        (
            "Too many MFA attempts; try again in 15 minutes",
            "platform.auth.mfa.errors.tooManyMfaAttemptsTryAgainIn15Minutes",
        ),
    ],
    prefixes: &[],
};

pub fn register_messages() {
    register(&MESSAGES);
}
