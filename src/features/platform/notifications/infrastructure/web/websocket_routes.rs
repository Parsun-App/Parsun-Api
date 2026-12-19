use laravel::prelude::*;

use crate::features::platform::notifications::infrastructure::messaging::stomp_websocket;

pub fn routes(route: &mut Router) {
    route.get("/ws", stomp_websocket::ws_handler);
}
