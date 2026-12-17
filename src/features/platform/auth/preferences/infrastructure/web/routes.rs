use laravel::prelude::*;

use super::user_preferences_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.get("/auth/preferences", user_preferences_controller::current);
    route.put("/auth/preferences", user_preferences_controller::update);
}
