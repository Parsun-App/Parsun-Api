use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[PermissionModule::new(
    "USERS",
    "users",
    &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE"],
)];
