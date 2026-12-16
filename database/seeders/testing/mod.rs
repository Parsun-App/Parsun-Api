use laravel::db::seeder;

#[seeder]
pub async fn testing() -> laravel::Result<()> {
    super::default_data().await?;
    Ok(())
}
