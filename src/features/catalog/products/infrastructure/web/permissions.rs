use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[PermissionModule::new(
    "CATALOG_PRODUCTS",
    "catalog_products",
    &[
        "VIEW_LIST",
        "VIEW_DETAIL",
        "EDIT",
        "DELETE",
        "CREATE",
        "COMMERCIAL_CATALOG_PDF",
    ],
)];
