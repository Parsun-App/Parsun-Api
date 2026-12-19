use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[PermissionModule::new(
    "INVENTORY_WAREHOUSES",
    "inventory_warehouses",
    &[
        "VIEW_LIST",
        "VIEW_DETAIL",
        "EDIT",
        "DELETE",
        "CREATE",
        "VIEW_STOCK",
        "MOVEMENT_HISTORY",
        "RECORD_ENTRY",
        "RECORD_EXIT",
        "RECORD_ADJUSTMENT",
        "RECORD_TRANSFER",
        "REPORT_STOCK",
        "REPORT_MOVEMENTS",
    ],
)];
