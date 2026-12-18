use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[PermissionModule::new(
    "ROLES",
    "roles",
    &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE"],
)];
