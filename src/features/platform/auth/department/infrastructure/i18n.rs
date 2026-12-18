use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Department name already exists",
            "platform.auth.department.errors.departmentNameAlreadyExists",
        ),
        (
            "Reassign users before deactivating department",
            "platform.auth.department.errors.reassignUsersBeforeDeactivatingDepartment",
        ),
        (
            "Reassign users before deleting department",
            "platform.auth.department.errors.reassignUsersBeforeDeletingDepartment",
        ),
        (
            "User administration required",
            "platform.auth.department.errors.userAdministrationRequired",
        ),
        (
            "Version is required",
            "platform.auth.department.errors.versionIsRequired",
        ),
    ],
    prefixes: &[],
};

pub fn register_messages() {
    register(&MESSAGES);
}
