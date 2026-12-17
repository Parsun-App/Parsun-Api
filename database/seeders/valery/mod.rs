pub mod catalog;
pub mod csv;
pub mod finance;
pub mod partners;

use laravel::db::seeder;

#[seeder]
pub async fn valery() -> laravel::Result<()> {
    super::default_data().await?;
    catalog::valery_catalog().await?;
    catalog::valery_products().await?;
    catalog::valery_prices().await?;
    catalog::valery_stock().await?;
    partners::valery_customers().await?;
    partners::valery_suppliers().await?;
    finance::valery_invoices().await?;
    finance::valery_receivables().await?;
    finance::valery_payment_methods().await?;
    partners::valery_customer_access().await?;
    Ok(())
}
