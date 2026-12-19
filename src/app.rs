use laravel::Application;
use laravel::auth::Authenticate;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use serde_json::json;

use crate::features::platform::auth::authentication::infrastructure::security::JwtGuard;
use crate::features::routes;
use crate::shared::infrastructure::i18n::SetLocale;
use crate::shared::infrastructure::web::health_routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    crate::shared::infrastructure::i18n::shared_business_messages::register_messages();
    crate::features::register_business_messages();
    Application::configure()
        .with_errors(|errors, _| {
            crate::shared::infrastructure::i18n::validation::configure(errors);
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_routing(|routing, _| {
            routing
                .api(api_routes)
                .routes(health_routes::routes)
                .routes(
                    crate::features::platform::notifications::infrastructure::web::websocket_routes::routes,
                )
                .health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}

fn api_routes(route: &mut Router) {
    route.middleware(SetLocale).group(|route| {
        route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
        route.get("/files/{*path}", crate::shared::infrastructure::web::file_controller::show);

        routes::public_routes(route);

        route
            .middleware(Authenticate::via::<JwtGuard>())
            .group(routes::protected_routes);
    });
}
