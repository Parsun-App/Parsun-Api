pub mod product_controller;
pub mod routes;
pub use routes::{protected_routes, public_routes};

pub mod permission_middleware;
pub mod permissions;
pub mod product_controller_helpers;
