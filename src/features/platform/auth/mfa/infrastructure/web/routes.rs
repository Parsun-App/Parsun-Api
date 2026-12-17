use laravel::prelude::*;

use super::mfa_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.get("/auth/mfa", mfa_controller::status);
    route.post("/auth/mfa/setup", mfa_controller::setup);
    route.post("/auth/mfa/enable", mfa_controller::enable);
    route.post("/auth/mfa/disable", mfa_controller::disable);
    route.post("/auth/mfa/verify", mfa_controller::verify);
}
