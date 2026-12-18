use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Account unavailable",
            "platform.auth.authorization.errors.accountUnavailable",
        ),
        (
            "At least one active system administrator must remain",
            "platform.auth.authorization.errors.atLeastOneActiveSystemAdministratorMustRemain",
        ),
        (
            "Cannot delegate permissions you do not possess",
            "platform.auth.authorization.errors.cannotDelegatePermissionsYouDoNotPossess",
        ),
        (
            "Department not found",
            "platform.auth.authorization.errors.departmentNotFound",
        ),
        (
            "Only a system administrator can assign the protected role",
            "platform.auth.authorization.errors.onlyASystemAdministratorCanAssignTheProtectedRole",
        ),
        (
            "Permissions are required",
            "platform.auth.authorization.errors.permissionsAreRequired",
        ),
        (
            "READ is required before other actions",
            "platform.auth.authorization.errors.readIsRequiredBeforeOtherActions",
        ),
        (
            "Role and department are required",
            "platform.auth.authorization.errors.roleAndDepartmentAreRequired",
        ),
        ("Role not found", "platform.auth.authorization.errors.roleNotFound"),
        ("Role unavailable", "platform.auth.authorization.errors.roleUnavailable"),
        (
            "Select active role and department",
            "platform.auth.authorization.errors.selectActiveRoleAndDepartment",
        ),
        (
            "Unsupported permission",
            "platform.auth.authorization.errors.unsupportedPermission",
        ),
        ("User not found", "platform.auth.authorization.errors.userNotFound"),
    ],
    prefixes: &[],
};

pub fn register_messages() {
    register(&MESSAGES);
}
