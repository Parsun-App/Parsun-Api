use laravel::testing::prelude::*;

#[laravel::test]
async fn default_connection_queries_postgres(_app: Application) -> laravel::Result<()> {
    let total: Option<i64> = laravel::db::query!("SELECT COUNT(*) FROM companies")
        .scalar::<i64>()
        .await?;

    assert!(total.unwrap_or(0) >= 1);
    Ok(())
}
