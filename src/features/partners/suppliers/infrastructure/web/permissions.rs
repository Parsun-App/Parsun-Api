use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[PermissionModule::new(
    "CONTACTS_SUPPLIERS",
    "suppliers",
    &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE"],
)];
