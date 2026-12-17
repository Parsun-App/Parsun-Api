use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use super::company_controller;
use crate::features::platform::company::settings::infrastructure::web::company_settings_controller;
use crate::features::platform::company::units::infrastructure::web::company_unit_settings_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
            route.get("/company", company_controller::find);
            route.put("/company", company_controller::update);
            route.post("/company/logo", company_controller::upload_logo);
            route.delete("/company/logo", company_controller::delete_logo);
            route.get("/company/logo", company_controller::logo);
            route.post("/company/pdf-logo", company_controller::upload_pdf_logo);
            route.delete("/company/pdf-logo", company_controller::delete_pdf_logo);
            route.get("/company/pdf-logo", company_controller::pdf_logo);
            route.post("/company/pdf-logo/preview", company_controller::preview_pdf_logo);

            route.get("/company/settings", company_settings_controller::get);
            route.put("/company/settings", company_settings_controller::update);

            route.get("/company/units", company_unit_settings_controller::get);
            route.get("/company/units/presets", company_unit_settings_controller::presets);
            route.put("/company/units", company_unit_settings_controller::update);
    });
}
