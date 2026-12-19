use crate::features::platform::auth::authorization::domain::services::permission_spec::PermissionModule;

pub fn modules() -> Vec<PermissionModule> {
    let mut result = Vec::new();
    result.extend_from_slice(crate::features::analytics::dashboard::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(crate::features::catalog::categories::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(crate::features::catalog::price_types::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(crate::features::catalog::products::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(
        crate::features::finance::treasury::reporting::infrastructure::web::permissions::PERMISSIONS,
    );
    result
        .extend_from_slice(crate::features::finance::treasury::payables::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(
        crate::features::finance::treasury::payment_methods::infrastructure::web::permissions::PERMISSIONS,
    );
    result.extend_from_slice(
        crate::features::finance::treasury::receivables::infrastructure::web::permissions::PERMISSIONS,
    );
    result.extend_from_slice(
        crate::features::inventory::warehouses::management::infrastructure::web::permissions::PERMISSIONS,
    );
    result.extend_from_slice(
        crate::features::partners::customers::profile::infrastructure::web::permissions::PERMISSIONS,
    );
    result.extend_from_slice(crate::features::partners::suppliers::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(crate::features::platform::audit::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(
        crate::features::platform::auth::authorization::infrastructure::web::permissions::PERMISSIONS,
    );
    result
        .extend_from_slice(crate::features::platform::auth::department::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(crate::features::platform::auth::role::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(crate::features::platform::auth::user::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(crate::features::platform::company::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(crate::features::portal::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(crate::features::procurement::purchases::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(crate::features::sales::invoices::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(crate::features::sales::orders::infrastructure::web::permissions::PERMISSIONS);
    result.extend_from_slice(crate::features::sales::quotes::infrastructure::web::permissions::PERMISSIONS);
    result
}

pub fn module(name: &str) -> Option<PermissionModule> {
    modules().into_iter().find(|module| module.name == name)
}

pub fn all_permissions() -> Vec<String> {
    let mut permissions: Vec<String> = modules()
        .into_iter()
        .flat_map(|module| {
            module
                .actions
                .iter()
                .map(move |action| format!("{}_{}", module.name, action))
        })
        .collect();
    permissions.sort();
    permissions.dedup();
    permissions
}
