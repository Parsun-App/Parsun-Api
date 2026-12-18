use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Current password is incorrect",
            "platform.auth.user.errors.currentPasswordIsIncorrect",
        ),
        (
            "Current password is required",
            "platform.auth.user.errors.currentPasswordIsRequired",
        ),
        (
            "Email and password are required",
            "platform.auth.user.errors.emailAndPasswordAreRequired",
        ),
        ("Invalid phone number", "platform.auth.user.errors.invalidPhoneNumber"),
        (
            "Password must contain at least one digit",
            "platform.auth.user.errors.passwordMustContainAtLeastOneDigit",
        ),
        (
            "Password must contain at least one lowercase letter",
            "platform.auth.user.errors.passwordMustContainAtLeastOneLowercaseLetter",
        ),
        (
            "Password must contain at least one special character",
            "platform.auth.user.errors.passwordMustContainAtLeastOneSpecialCharacter",
        ),
        (
            "Password must contain at least one uppercase letter",
            "platform.auth.user.errors.passwordMustContainAtLeastOneUppercaseLetter",
        ),
        (
            "Required text is missing",
            "platform.auth.user.errors.requiredTextIsMissing",
        ),
        ("User name is required", "platform.auth.user.errors.userNameIsRequired"),
        ("Usuario no encontrado", "platform.auth.user.errors.userNotFound"),
        ("User ID cannot be null", "platform.auth.user.errors.userIdCannotBeNull"),
        ("Email cannot be null", "platform.auth.user.errors.emailCannotBeNull"),
        (
            "User name cannot be null",
            "platform.auth.user.errors.userNameCannotBeNull",
        ),
        (
            "Password cannot be null",
            "platform.auth.user.errors.passwordCannotBeNull",
        ),
        (
            "New password cannot be null",
            "platform.auth.user.errors.newPasswordCannotBeNull",
        ),
        ("Role cannot be null", "platform.auth.user.errors.roleCannotBeNull"),
        ("Module cannot be null", "platform.auth.user.errors.moduleCannotBeNull"),
        (
            "Email cannot be null or empty",
            "platform.auth.user.errors.emailCannotBeNullOrEmpty",
        ),
        (
            "Email cannot exceed 255 characters",
            "platform.auth.user.errors.emailCannotExceed255Characters",
        ),
        (
            "User name cannot be null or empty",
            "platform.auth.user.errors.userNameCannotBeNullOrEmpty",
        ),
        (
            "User ID string cannot be null or empty",
            "platform.auth.user.errors.userIdStringCannotBeNullOrEmpty",
        ),
        (
            "Hashed password cannot be null or empty",
            "platform.auth.user.errors.hashedPasswordCannotBeNullOrEmpty",
        ),
        (
            "Password cannot be null or empty",
            "platform.auth.user.errors.passwordCannotBeNullOrEmpty",
        ),
    ],
    prefixes: &[
        (
            "Invalid User ID format: ",
            "platform.auth.user.errors.theUserIdentifierIsInvalid",
        ),
        (
            "Email already in use: ",
            "platform.auth.user.errors.theEmailAddressIsAlreadyInUse",
        ),
        (
            "Email already registered: ",
            "platform.auth.user.errors.theEmailAddressIsAlreadyRegistered",
        ),
        (
            "Unsupported user field: ",
            "platform.auth.user.errors.theSpecifiedUserFieldCannotBeUpdated",
        ),
        (
            "Unsupported own profile field: ",
            "platform.auth.user.errors.theSpecifiedProfileFieldCannotBeUpdated",
        ),
        ("User not found with id: ", "platform.auth.user.errors.userNotFound"),
        ("User not found with ID: ", "platform.auth.user.errors.userNotFound"),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
