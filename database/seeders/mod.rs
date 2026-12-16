pub mod default_data;
pub mod testing;
pub mod valery;

use laravel::db::seeder;

pub use default_data::default_data;
pub use testing::testing;

use valery::catalog::{
    valery_catalog, valery_prices, valery_products, valery_stock,
};
use valery::finance::{valery_invoices, valery_payment_methods, valery_receivables};
use valery::partners::{valery_customer_access, valery_customers, valery_suppliers};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    default_data().await?;
    valery_catalog().await?;
    valery_products().await?;
    valery_prices().await?;
    valery_stock().await?;
    valery_customers().await?;
    valery_suppliers().await?;
    valery_invoices().await?;
    valery_receivables().await?;
    valery_payment_methods().await?;
    valery_customer_access().await?;
    Ok(())
}
