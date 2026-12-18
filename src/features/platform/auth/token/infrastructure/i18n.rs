use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Expiration date cannot be in the past",
            "platform.auth.token.errors.expirationDateCannotBeInThePast",
        ),
        (
            "Invalid refresh token",
            "platform.auth.token.errors.invalidRefreshToken",
        ),
        (
            "Refresh token is expired or revoked",
            "platform.auth.token.errors.refreshTokenIsExpiredOrRevoked",
        ),
        (
            "Refresh token is required",
            "platform.auth.token.errors.refreshTokenIsRequired",
        ),
        (
            "This token does not belong to a User",
            "platform.auth.token.errors.thisTokenDoesNotBelongToAUser",
        ),
        (
            "RefreshToken ID cannot be null",
            "platform.auth.token.errors.refreshtokenIdCannotBeNull",
        ),
        (
            "Subject ID cannot be null or empty",
            "platform.auth.token.errors.subjectIdCannotBeNullOrEmpty",
        ),
        (
            "Subject type cannot be null",
            "platform.auth.token.errors.subjectTypeCannotBeNull",
        ),
        (
            "Token cannot be null or empty",
            "platform.auth.token.errors.tokenCannotBeNullOrEmpty",
        ),
        (
            "Expiration date cannot be null",
            "platform.auth.token.errors.expirationDateCannotBeNull",
        ),
        (
            "RefreshToken ID string cannot be null or empty",
            "platform.auth.token.errors.refreshtokenIdStringCannotBeNullOrEmpty",
        ),
    ],
    prefixes: &[(
        "Invalid RefreshToken ID format: ",
        "platform.auth.token.errors.theRefreshTokenIdentifierIsInvalid",
    )],
};

pub fn register_messages() {
    register(&MESSAGES);
}
