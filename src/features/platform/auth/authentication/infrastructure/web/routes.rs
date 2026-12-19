use laravel::prelude::*;

use crate::features::platform::auth::authentication::infrastructure::web::auth_controller;

pub fn public_routes(route: &mut Router) {
    route.post("/auth/login", auth_controller::login);
    route.post("/auth/refresh", auth_controller::refresh);
    route.post("/auth/logout", auth_controller::logout);
}

pub fn protected_routes(route: &mut Router) {
    route.get("/auth/profile", auth_controller::profile);
    route.post("/auth/verify-password", auth_controller::verify_password);
}
