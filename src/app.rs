use laravel::auth::Authenticate;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::Application;
use serde_json::json;

use crate::features::analytics::dashboard::infrastructure::web::routes as dashboard_routes;
use crate::features::catalog::categories::infrastructure::web::routes as category_routes;
use crate::features::catalog::price_types::infrastructure::web::routes as price_type_routes;
use crate::features::catalog::products::infrastructure::web::routes as product_routes;
use crate::features::finance::treasury::payables::infrastructure::web::routes as payables_routes;
use crate::features::finance::treasury::payment_methods::infrastructure::web::routes as payment_method_routes;
use crate::features::finance::treasury::payments::collection::infrastructure::web::routes as collection_payment_routes;
use crate::features::finance::treasury::payments::payable::infrastructure::web::routes as payable_payment_routes;
use crate::features::finance::treasury::receivables::infrastructure::web::routes as receivables_routes;
use crate::features::inventory::warehouses::management::infrastructure::web::routes as warehouse_management_routes;
use crate::features::inventory::warehouses::stock::infrastructure::web::routes as warehouse_stock_routes;
use crate::features::partners::customers::balance::infrastructure::web::routes as customer_balance_routes;
use crate::features::partners::customers::credit::infrastructure::web::routes as customer_credit_routes;
use crate::features::partners::customers::profile::infrastructure::web::routes as customer_profile_routes;
use crate::features::partners::customers::warehouse_access::infrastructure::web::routes as customer_warehouse_access_routes;
use crate::features::partners::suppliers::infrastructure::web::routes as supplier_routes;
use crate::features::platform::audit::infrastructure::web::routes as audit_routes;
use crate::features::platform::auth::authentication::infrastructure::security::JwtGuard;
use crate::features::platform::auth::authentication::infrastructure::web::routes as auth_routes;
use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::RequireRoutePermission;
use crate::features::platform::auth::authorization::infrastructure::web::routes as authorization_routes;
use crate::features::platform::auth::department::infrastructure::web::routes as department_routes;
use crate::features::platform::auth::mfa::infrastructure::web::routes as mfa_routes;
use crate::features::platform::auth::preferences::infrastructure::web::routes as preference_routes;
use crate::features::platform::auth::role::infrastructure::web::routes as role_routes;
use crate::features::platform::auth::user::infrastructure::web::routes as auth_user_routes;
use crate::features::platform::company::infrastructure::web::routes as company_routes;
use crate::features::platform::notifications::infrastructure::web::routes as notification_routes;
use crate::features::portal::infrastructure::web::routes as portal_routes;
use crate::features::procurement::purchases::infrastructure::web::routes as procurement_routes;
use crate::features::sales::invoices::infrastructure::web::routes as invoice_routes;
use crate::features::sales::orders::infrastructure::web::routes as order_routes;
use crate::features::sales::quotes::infrastructure::web::routes as quote_routes;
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
                .health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}

fn api_routes(route: &mut Router) {
    route.middleware(SetLocale).group(|route| {

        route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

        auth_routes::public_routes(route);
        auth_user_routes::public_routes(route);
        authorization_routes::public_routes(route);
        mfa_routes::public_routes(route);
        preference_routes::public_routes(route);
        department_routes::public_routes(route);
        role_routes::public_routes(route);
        audit_routes::public_routes(route);
        company_routes::public_routes(route);
        notification_routes::public_routes(route);
        dashboard_routes::public_routes(route);
        category_routes::public_routes(route);
        price_type_routes::public_routes(route);
        procurement_routes::public_routes(route);
        payment_method_routes::public_routes(route);
        collection_payment_routes::public_routes(route);
        payable_payment_routes::public_routes(route);
        receivables_routes::public_routes(route);
        payables_routes::public_routes(route);
        warehouse_stock_routes::public_routes(route);
        warehouse_management_routes::public_routes(route);
        customer_profile_routes::public_routes(route);
        customer_balance_routes::public_routes(route);
        customer_credit_routes::public_routes(route);
        customer_warehouse_access_routes::public_routes(route);
        supplier_routes::public_routes(route);
        portal_routes::public_routes(route);
        invoice_routes::public_routes(route);
        order_routes::public_routes(route);
        quote_routes::public_routes(route);
        product_routes::public_routes(route);

        route
            .middleware(Authenticate::via::<JwtGuard>())
            .middleware(RequireRoutePermission)
            .group(|route| {
                auth_routes::protected_routes(route);
                auth_user_routes::protected_routes(route);
                authorization_routes::protected_routes(route);
                mfa_routes::protected_routes(route);
                preference_routes::protected_routes(route);
                department_routes::protected_routes(route);
                role_routes::protected_routes(route);
                audit_routes::protected_routes(route);
                company_routes::protected_routes(route);
                notification_routes::protected_routes(route);
                dashboard_routes::protected_routes(route);
                category_routes::protected_routes(route);
                price_type_routes::protected_routes(route);
                product_routes::protected_routes(route);
                procurement_routes::protected_routes(route);
                payment_method_routes::protected_routes(route);
                collection_payment_routes::protected_routes(route);
                payable_payment_routes::protected_routes(route);
                receivables_routes::protected_routes(route);
                payables_routes::protected_routes(route);
                warehouse_stock_routes::protected_routes(route);
                warehouse_management_routes::protected_routes(route);
                customer_profile_routes::protected_routes(route);
                customer_balance_routes::protected_routes(route);
                customer_credit_routes::protected_routes(route);
                customer_warehouse_access_routes::protected_routes(route);
                supplier_routes::protected_routes(route);
                portal_routes::protected_routes(route);
                invoice_routes::protected_routes(route);
                order_routes::protected_routes(route);
                quote_routes::protected_routes(route);
            });

    });
}
