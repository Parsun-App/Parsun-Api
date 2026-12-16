use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/actuator/health", async || Json(json!({ "status": "UP" })));
}
