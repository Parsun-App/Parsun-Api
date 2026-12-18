use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[PermissionModule::new(
    "FINANCE_TREASURY_RECEIVABLES",
    "finance_treasury_receivables",
    &[
        "VIEW_LIST",
        "VIEW_DEBT",
        "REPORT_PDF",
        "PAY_ALL",
        "PARTIAL_PAYMENT",
        "PAY_DIRECT",
        "PAY_WITH_VALIDATION",
        "REFUND",
        "ADVANCE",
        "APPROVE_PAYMENT",
        "REJECT_PAYMENT",
        "EDIT",
        "DELETE",
    ],
)];
