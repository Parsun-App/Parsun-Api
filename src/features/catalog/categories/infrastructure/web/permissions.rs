use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[PermissionModule::new(
    "CATALOG_CATEGORIES",
    "catalog_categories",
    &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE"],
)];
