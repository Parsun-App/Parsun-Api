use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use super::{auth_user_controller, user_controller, user_photo_controller};
use crate::features::platform::auth::user::verification::infrastructure::web::email_verification_controller;

pub fn public_routes(route: &mut Router) {
    route.post("/auth/email-verification/confirm", email_verification_controller::confirm);
}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
            route.post("/auth/register", auth_user_controller::register);
            route.put("/auth/profile", auth_user_controller::update_profile);
            route.patch("/auth/change-password", auth_user_controller::change_password);
            route.patch("/auth/profile/email", auth_user_controller::change_email);
            route.post("/auth/email-verification/resend", email_verification_controller::resend);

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
    });
}
