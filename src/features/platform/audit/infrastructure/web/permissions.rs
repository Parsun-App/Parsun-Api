use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[
    PermissionModule::new("AUDIT_TRAIL", "audit_trail", &["VIEW_LIST"]),
];
