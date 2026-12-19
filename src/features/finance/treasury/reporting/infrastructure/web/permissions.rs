use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[PermissionModule::new(
    "FINANCE_TREASURY_CASH_CLOSING",
    "finance_treasury_cash_closing",
    &["REPORT_PDF"],
)];
