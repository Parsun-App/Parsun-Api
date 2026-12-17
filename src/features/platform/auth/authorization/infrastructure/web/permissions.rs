use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub const PERMISSIONS: &[PermissionModule] = &[
    PermissionModule::new("SYSTEM", "system", &["TOGGLE_ACTIVE"]),
];
