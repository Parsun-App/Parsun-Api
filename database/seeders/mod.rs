mod base;
pub mod default_data;
pub mod testing;
pub mod valery;

use laravel::db::seeder;

pub use base::base;
pub use default_data::default_data;
pub use testing::testing;
pub use valery::catalog::{valery_catalog, valery_prices, valery_products, valery_stock};
pub use valery::finance::{valery_invoices, valery_payment_methods, valery_receivables};
pub use valery::partners::{valery_customer_access, valery_customers, valery_suppliers};
pub use valery::valery;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let dataset = std::env::var("SEED_DATASET")
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    if dataset == "valery" {
        valery().await?;
    } else {
        base().await?;
    }
    Ok(())
}
