use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[
    PermissionModule::new(
        "PURCHASES",
        "purchases",
        &[
            "VIEW_LIST",
            "VIEW_DETAIL",
            "EDIT",
            "DELETE",
            "CREATE",
            "REPORT_PDF",
            "DOWNLOAD_PDF",
            "CONFIRM",
            "CANCEL",
        ],
    ),
    PermissionModule::new(
        "PURCHASES_RETURNS",
        "purchases_returns",
        &["VIEW_LIST", "VIEW_DETAIL", "DELETE", "CREATE", "DOWNLOAD_PDF", "REPORT_PDF"],
    ),
];
