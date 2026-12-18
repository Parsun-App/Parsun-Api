use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Account is not active",
            "platform.auth.authentication.errors.accountIsNotActive",
        ),
        (
            "Email is required",
            "platform.auth.authentication.errors.emailIsRequired",
        ),
        (
            "Invalid email or password",
            "platform.auth.authentication.errors.invalidEmailOrPassword",
        ),
        (
            "Password is required",
            "platform.auth.authentication.errors.passwordIsRequired",
        ),
        (
            "User cannot be null",
            "platform.auth.authentication.errors.userCannotBeNull",
        ),
    ],
    prefixes: &[],
};

pub fn register_messages() {
    register(&MESSAGES);
}
