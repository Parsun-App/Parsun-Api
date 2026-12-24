use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[PermissionModule::new(
    "CONTACTS_CUSTOMERS",
    "customers",
    &[
        "VIEW_LIST",
        "VIEW_DETAIL",
        "EDIT",
        "DELETE",
        "CREATE",
        "VIEW_BALANCE",
        "BALANCE",
        "REPORT_BALANCE",
    ],
)];
