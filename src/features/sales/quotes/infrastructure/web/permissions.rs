use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[PermissionModule::new(
    "SALES_QUOTES",
    "sales_quotes",
    &[
        "VIEW_LIST",
        "VIEW_DETAIL",
        "EDIT",
        "DELETE",
        "CREATE",
        "REPORT_PDF",
        "DOWNLOAD_PDF",
        "CONVERT_TO_ORDER",
        "CONVERT_TO_INVOICE",
        "CANCEL",
    ],
)];
