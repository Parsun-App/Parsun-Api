pub mod product_controller;
pub mod routes;
pub use routes::{protected_routes, public_routes};

pub mod permissions;
pub mod permission_middleware;
