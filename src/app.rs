use laravel::auth::Authenticate;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::Application;
use serde_json::json;

use crate::features::analytics::dashboard::infrastructure::web::routes as dashboard_routes;
use crate::features::catalog::categories::infrastructure::web::routes as category_routes;
use crate::features::catalog::price_types::infrastructure::web::routes as price_type_routes;
use crate::features::catalog::products::infrastructure::web::routes as product_routes;
use crate::features::finance::treasury::infrastructure::web::routes as finance_routes;
use crate::features::inventory::warehouses::infrastructure::web::routes as inventory_routes;
use crate::features::partners::infrastructure::web::routes as partners_routes;
use crate::features::platform::auth::authentication::infrastructure::security::JwtGuard;
use crate::features::platform::auth::authentication::infrastructure::web::routes as auth_routes;
use crate::features::platform::auth::authorization::infrastructure::web::routes as authorization_routes;
use crate::features::platform::infrastructure::web::health_routes as platform_health_routes;
use crate::features::platform::infrastructure::web::routes as platform_routes;
use crate::features::portal::infrastructure::web::routes as portal_routes;
use crate::features::procurement::purchases::infrastructure::web::routes as procurement_routes;
use crate::features::sales::infrastructure::web::routes as sales_routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_routing(|routing, _| {
            routing
                .api(api_routes)
                .routes(platform_health_routes::routes)
                .health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}

fn health_routes(route: &mut Router) {
    route.get("/actuator/health", async || Json(json!({ "status": "UP" })));
}

fn api_routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    auth_routes::public_routes(route);
    platform_routes::public_routes(route);
    dashboard_routes::public_routes(route);
    authorization_routes::public_routes(route);
    category_routes::public_routes(route);
    price_type_routes::public_routes(route);
    procurement_routes::public_routes(route);
    finance_routes::public_routes(route);
    inventory_routes::public_routes(route);
    partners_routes::public_routes(route);
    portal_routes::public_routes(route);
    sales_routes::public_routes(route);
    product_routes::public_routes(route);

    route
        .middleware(Authenticate::via::<JwtGuard>())
        .group(|route| {
            auth_routes::protected_routes(route);
            platform_routes::protected_routes(route);
            dashboard_routes::protected_routes(route);
            authorization_routes::protected_routes(route);
            category_routes::protected_routes(route);
            price_type_routes::protected_routes(route);
            product_routes::protected_routes(route);
            procurement_routes::protected_routes(route);
            finance_routes::protected_routes(route);
            inventory_routes::protected_routes(route);
            partners_routes::protected_routes(route);
            portal_routes::protected_routes(route);
            sales_routes::protected_routes(route);
        });
}
