use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[PermissionModule::new(
    "SALES_ORDERS",
    "sales_orders",
    &[
        "VIEW_LIST",
        "VIEW_DETAIL",
        "EDIT",
        "DELETE",
        "CREATE",
        "REPORT_PDF",
        "DOWNLOAD_PDF",
        "CONFIRM",
        "CONVERT_TO_INVOICE",
        "CANCEL",
    ],
)];
