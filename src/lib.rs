mod app;
pub mod analytics;
pub mod catalog;
pub mod config;
mod console;
pub mod finance;
pub mod inventory;
pub mod partners;
pub mod platform;
pub mod portal;
pub mod procurement;
pub mod sales;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod shared;
pub mod testing;

pub use app::{configure, create};
