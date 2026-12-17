use laravel::prelude::*;

use super::quote_controller;
use crate::features::sales::quotes::reporting::infrastructure::web::quotes_report_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    quote_controller::protected_routes(route);
    quotes_report_controller::protected_routes(route);
}
