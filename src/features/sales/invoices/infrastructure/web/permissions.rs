use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[
    PermissionModule::new(
        "SALES_INVOICES_INVOICES",
        "sales_invoices_invoices",
        &[
            "VIEW_LIST",
            "VIEW_DETAIL",
            "EDIT",
            "DELETE",
            "CREATE",
            "REPORT_PDF",
            "DOWNLOAD_PDF",
            "REPORT_SALES",
            "REPORT_TOP_PRODUCTS",
            "CONFIRM",
            "CANCEL",
            "DUPLICATE",
        ],
    ),
    PermissionModule::new(
        "SALES_INVOICES_RETURNS",
        "sales_invoices_returns",
        &["VIEW_LIST", "VIEW_DETAIL", "DELETE", "CREATE", "DOWNLOAD_PDF", "REPORT_PDF"],
    ),
    PermissionModule::new(
        "SALES_INVOICES_CREDIT_NOTES",
        "sales_invoices_credit_notes",
        &["VIEW_LIST", "VIEW_DETAIL", "DELETE", "CREATE"],
    ),
    PermissionModule::new(
        "SALES_INVOICES_DEBIT_NOTES",
        "sales_invoices_debit_notes",
        &["VIEW_LIST", "VIEW_DETAIL", "DELETE", "CREATE"],
    ),
];
