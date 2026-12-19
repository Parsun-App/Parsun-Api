use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[
    PermissionModule::new("PORTAL_DASHBOARD", "portal_dashboard", &["VIEW"]),
    PermissionModule::new(
        "PORTAL_PRODUCTS",
        "portal_products",
        &["VIEW_LIST", "COMMERCIAL_CATALOG_PDF"],
    ),
    PermissionModule::new(
        "PORTAL_QUOTES",
        "portal_quotes",
        &[
            "VIEW_LIST",
            "VIEW_DETAIL",
            "CREATE",
            "EDIT",
            "CANCEL",
            "CONVERT_TO_ORDER",
            "DOWNLOAD_PDF",
        ],
    ),
    PermissionModule::new(
        "PORTAL_ORDERS",
        "portal_orders",
        &[
            "VIEW_LIST",
            "VIEW_DETAIL",
            "CREATE",
            "EDIT",
            "CONFIRM",
            "CANCEL",
            "DOWNLOAD_PDF",
        ],
    ),
    PermissionModule::new(
        "PORTAL_INVOICES",
        "portal_invoices",
        &["VIEW_LIST", "VIEW_DETAIL", "DOWNLOAD_PDF"],
    ),
    PermissionModule::new(
        "PORTAL_PAYMENTS",
        "portal_payments",
        &[
            "VIEW_LIST",
            "VIEW_DETAIL",
            "CREATE",
            "PAY_ALL",
            "PARTIAL_PAYMENT",
            "PAY_DIRECT",
        ],
    ),
    PermissionModule::new("PORTAL_PROFILE", "portal_profile", &["VIEW_LIST", "EDIT"]),
];
