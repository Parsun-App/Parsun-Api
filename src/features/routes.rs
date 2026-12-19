use laravel::prelude::*;

macro_rules! each_route_module {
    ($route:expr, $method:ident) => {{
        crate::features::platform::auth::authentication::infrastructure::web::routes::$method($route);
        crate::features::platform::auth::user::infrastructure::web::routes::$method($route);
        crate::features::platform::auth::authorization::infrastructure::web::routes::$method($route);
        crate::features::platform::auth::mfa::infrastructure::web::routes::$method($route);
        crate::features::platform::auth::preferences::infrastructure::web::routes::$method($route);
        crate::features::platform::auth::department::infrastructure::web::routes::$method($route);
        crate::features::platform::auth::role::infrastructure::web::routes::$method($route);
        crate::features::platform::audit::infrastructure::web::routes::$method($route);
        crate::features::platform::company::infrastructure::web::routes::$method($route);
        crate::features::platform::notifications::infrastructure::web::routes::$method($route);
        crate::features::analytics::dashboard::infrastructure::web::routes::$method($route);
        crate::features::catalog::categories::infrastructure::web::routes::$method($route);
        crate::features::catalog::price_types::infrastructure::web::routes::$method($route);
        crate::features::catalog::products::infrastructure::web::routes::$method($route);
        crate::features::procurement::purchases::infrastructure::web::routes::$method($route);
        crate::features::finance::treasury::reporting::infrastructure::web::routes::$method($route);
        crate::features::finance::treasury::payment_methods::infrastructure::web::routes::$method($route);
        crate::features::finance::treasury::payments::collection::infrastructure::web::routes::$method($route);
        crate::features::finance::treasury::payments::payable::infrastructure::web::routes::$method($route);
        crate::features::finance::treasury::receivables::infrastructure::web::routes::$method($route);
        crate::features::finance::treasury::payables::infrastructure::web::routes::$method($route);
        crate::features::inventory::warehouses::stock::infrastructure::web::routes::$method($route);
        crate::features::inventory::warehouses::management::infrastructure::web::routes::$method($route);
        crate::features::partners::customers::profile::infrastructure::web::routes::$method($route);
        crate::features::partners::customers::balance::infrastructure::web::routes::$method($route);
        crate::features::partners::customers::credit::infrastructure::web::routes::$method($route);
        crate::features::partners::customers::warehouse_access::infrastructure::web::routes::$method($route);
        crate::features::partners::suppliers::infrastructure::web::routes::$method($route);
        crate::features::portal::infrastructure::web::routes::$method($route);
        crate::features::sales::invoices::infrastructure::web::routes::$method($route);
        crate::features::sales::orders::infrastructure::web::routes::$method($route);
        crate::features::sales::quotes::infrastructure::web::routes::$method($route);
    }};
}

pub fn public_routes(route: &mut Router) {
    each_route_module!(route, public_routes);
}

pub fn protected_routes(route: &mut Router) {
    each_route_module!(route, protected_routes);
}
