use laravel::prelude::*;

use super::notification_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.get("/notifications", notification_controller::list);
    route.get("/notifications/unread-count", notification_controller::unread_count);
    route.put("/notifications/read-all", notification_controller::mark_all_as_read);
    route.put("/notifications/{id}/read", notification_controller::mark_as_read);
    route.get("/notifications/preferences", notification_controller::preferences);
    route.put(
        "/notifications/preferences",
        notification_controller::update_preferences,
    );
}
