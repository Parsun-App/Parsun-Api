use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Protected or referenced role cannot be deleted",
            "platform.auth.role.errors.protectedOrReferencedRoleCannotBeDeleted",
        ),
        (
            "Protected system role cannot be changed",
            "platform.auth.role.errors.protectedSystemRoleCannotBeChanged",
        ),
        (
            "Reassign users before deactivating role",
            "platform.auth.role.errors.reassignUsersBeforeDeactivatingRole",
        ),
        (
            "Role name already exists",
            "platform.auth.role.errors.roleNameAlreadyExists",
        ),
    ],
    prefixes: &[],
};

pub fn register_messages() {
    register(&MESSAGES);
}
