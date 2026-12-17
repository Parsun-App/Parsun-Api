use laravel::prelude::*;

use crate::features::platform::audit::infrastructure::web::audit_controller;
use crate::features::platform::auth::authorization::infrastructure::web::permission_catalog_controller;
use crate::features::platform::auth::department::infrastructure::web::department_controller;
use crate::features::platform::auth::mfa::infrastructure::web::mfa_controller;
use crate::features::platform::auth::preferences::infrastructure::web::user_preferences_controller;
use crate::features::platform::auth::role::infrastructure::web::role_controller;
use crate::features::platform::auth::user::infrastructure::web::{
    auth_user_controller, user_controller, user_photo_controller,
};
use crate::features::platform::auth::user::verification::infrastructure::web::email_verification_controller;
use crate::features::platform::company::infrastructure::web::company_controller;
use crate::features::platform::company::settings::infrastructure::web::company_settings_controller;
use crate::features::platform::company::units::infrastructure::web::company_unit_settings_controller;
use crate::features::platform::notifications::infrastructure::web::notification_controller;

pub fn public_routes(route: &mut Router) {
    route.post("/auth/email-verification/confirm", email_verification_controller::confirm);
}

pub fn protected_routes(route: &mut Router) {
    route.post("/auth/register", auth_user_controller::register);
    route.put("/auth/profile", auth_user_controller::update_profile);
    route.patch("/auth/change-password", auth_user_controller::change_password);
    route.patch("/auth/profile/email", auth_user_controller::change_email);
    route.post("/auth/email-verification/resend", email_verification_controller::resend);

    route.get("/auth/mfa", mfa_controller::status);
    route.post("/auth/mfa/setup", mfa_controller::setup);
    route.post("/auth/mfa/enable", mfa_controller::enable);
    route.post("/auth/mfa/disable", mfa_controller::disable);
    route.post("/auth/mfa/verify", mfa_controller::verify);

    route.get("/auth/preferences", user_preferences_controller::current);
    route.put("/auth/preferences", user_preferences_controller::update);

    route.get("/departments", department_controller::list);
    route.get("/departments/options", department_controller::options);
    route.post("/departments", department_controller::create);
    route.get("/departments/{id}", department_controller::find);
    route.put("/departments/{id}", department_controller::update);
    route.delete("/departments/{id}", department_controller::delete);

    route.get("/roles", role_controller::list);
    route.get("/roles/options", role_controller::options);
    route.post("/roles", role_controller::create);
    route.get("/roles/{id}", role_controller::find);
    route.put("/roles/{id}", role_controller::update);
    route.delete("/roles/{id}", role_controller::delete);

    route.get("/users", user_controller::list);
    route.post("/users", user_controller::create);
    route.get("/users/{id}", user_controller::find);
    route.put("/users/{id}", user_controller::update);
    route.delete("/users/{id}", user_controller::delete);
    route.put("/users/{id}/email", user_controller::update_email);
    route.put("/users/{id}/password", user_controller::update_password);

    route.get("/auth/profile/photo", user_photo_controller::own_photo);
    route.post("/auth/profile/photo", user_photo_controller::upload_own_photo);
    route.delete("/auth/profile/photo", user_photo_controller::delete_own_photo);
    route.get("/users/{id}/photo", user_photo_controller::user_photo);
    route.post("/users/{id}/photo", user_photo_controller::upload_user_photo);
    route.delete("/users/{id}/photo", user_photo_controller::delete_user_photo);


    route.get("/notifications", notification_controller::list);
    route.get("/notifications/unread-count", notification_controller::unread_count);
    route.put("/notifications/read-all", notification_controller::mark_all_as_read);
    route.put("/notifications/{id}/read", notification_controller::mark_as_read);
    route.get("/notifications/preferences", notification_controller::preferences);
    route.put("/notifications/preferences", notification_controller::update_preferences);

    route.get("/audit-events", audit_controller::find);
    route.get("/audit-events/filter-options", audit_controller::filter_options);
    route.get("/audit-events/{id}", audit_controller::get);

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
}
