use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use super::department_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
            route.get("/departments", department_controller::list);
            route.get("/departments/options", department_controller::options);
            route.post("/departments", department_controller::create);
            route.get("/departments/{id}", department_controller::find);
            route.put("/departments/{id}", department_controller::update);
            route.delete("/departments/{id}", department_controller::delete);
    });
}
